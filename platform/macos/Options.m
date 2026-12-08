#import "Options.h"
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdbool.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

extern char *roman_read_settings(bool defaults);
extern char *roman_save_settings(const char *data, const char *assets);
extern void roman_free_settings(char *reply);
extern char *roman_download_catalog(void);
extern char *roman_start_download(const char *folder, uint8_t quality, const char *selected, void **download);
extern char *roman_poll_download(void *download);
extern void roman_stop_download(void *download);
extern void roman_drop_download(void *download);

static NSDictionary *readReply(char *reply) {
    if (!reply) return @{@"error": @"The settings could not be accessed."};
    NSData *data = [NSData dataWithBytes:reply length:strlen(reply)];
    roman_free_settings(reply);
    return [NSJSONSerialization JSONObjectWithData:data options:0 error:nil]
        ?: @{@"error": @"The settings could not be read."};
}

@interface DeepSkyGlideOptions () <NSTableViewDataSource, NSTableViewDelegate>
@end

@implementation DeepSkyGlideOptions {
    NSString *_assets;
    void (^_didSave)(void);
    NSArray<NSTextField *> *_fields;
    NSArray<NSString *> *_keys;
    NSMutableArray<NSString *> *_photos;
    NSString *_photoFolder;
    NSTableView *_table;
    NSTextField *_feedback;
    NSButton *_remove;
    NSButton *_up;
    NSButton *_down;
    NSButton *_downloadButton;
    NSButton *_saveButton;
    NSTextField *_quality;
    NSTextField *_downloadStatus;
    void *_download;
    NSTimer *_downloadTimer;
    NSArray<NSDictionary *> *_catalog;
    NSMutableArray<NSButton *> *_photoChecks;
    NSButton *_confirmDownload;
    NSTextField *_downloadTotal;
}

- (instancetype)initWithAssets:(NSString *)assets didSave:(void (^)(void))didSave {
    if (!(self = [super init])) return nil;
    _assets = [assets copy];
    _didSave = [didSave copy];
    _keys = @[@"speed", @"photo_seconds", @"fade_seconds", @"frames_per_second"];
    NSArray *titles = @[@"Flight speed (×)", @"Time per photo (seconds)",
                        @"Transition (seconds)", @"Frame rate (fps)"];
    NSArray *ranges = @[@"0.25–2", @"2–3600", @"0.5–30", @""];
    _panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 530, 483)
        styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    _panel.title = @"Deep Sky Glide Settings";

    NSMutableArray *fields = [NSMutableArray array];
    NSMutableArray *rows = [NSMutableArray array];
    for (NSUInteger i = 0; i < titles.count; i++) {
        NSTextField *label = [NSTextField labelWithString:titles[i]];
        NSTextField *field = [NSTextField textFieldWithString:@""];
        field.accessibilityLabel = titles[i];
        field.toolTip = ranges[i];
        [field.widthAnchor constraintEqualToConstant:93].active = YES;
        [fields addObject:field];
        [rows addObject:@[label, field, [NSTextField labelWithString:ranges[i]]]];
    }
    _fields = fields;
    NSGridView *grid = [NSGridView gridViewWithViews:rows];
    grid.rowSpacing = 7;
    grid.columnSpacing = 14;

    _table = [[NSTableView alloc] initWithFrame:NSZeroRect];
    _table.headerView = nil;
    _table.accessibilityLabel = @"Photos in playback order";
    _table.delegate = self;
    _table.dataSource = self;
    NSTableColumn *column = [[NSTableColumn alloc] initWithIdentifier:@"photo"];
    [_table addTableColumn:column];
    _table.columnAutoresizingStyle = NSTableViewLastColumnOnlyAutoresizingStyle;
    NSScrollView *scroll = [NSScrollView new];
    scroll.borderType = NSBezelBorder;
    scroll.hasVerticalScroller = YES;
    scroll.documentView = _table;
    [scroll.heightAnchor constraintEqualToConstant:119].active = YES;

    NSButton *add = [NSButton buttonWithTitle:@"Add Photos…" target:self action:@selector(addPhotos:)];
    _remove = [NSButton buttonWithTitle:@"Remove" target:self action:@selector(removePhoto:)];
    _up = [NSButton buttonWithTitle:@"Move Up" target:self action:@selector(movePhoto:)];
    _down = [NSButton buttonWithTitle:@"Move Down" target:self action:@selector(movePhoto:)];
    NSButton *demo = [NSButton buttonWithTitle:@"Use Demo Photos" target:self action:@selector(useDemo:)];
    NSStackView *photoButtons = [NSStackView stackViewWithViews:@[add, _remove, _up, _down, demo]];
    photoButtons.spacing = 5;
    NSTextField *photoTitle = [NSTextField labelWithString:@"Photos"];
    photoTitle.font = [NSFont boldSystemFontOfSize:NSFont.systemFontSize];
    NSButton *folder = [NSButton buttonWithTitle:@"Choose Folder…" target:self action:@selector(chooseFolder:)];
    NSStackView *photoHeader = [NSStackView stackViewWithViews:@[photoTitle, folder]];
    photoHeader.spacing = 12;

    _downloadButton = [NSButton buttonWithTitle:@"Download from NASA…" target:self action:@selector(downloadPhotos:)];
    _quality = [NSTextField textFieldWithString:@"90"];
    _quality.accessibilityLabel = @"JPEG quality (%)";
    [_quality.widthAnchor constraintEqualToConstant:44].active = YES;
    NSStackView *downloadControls = [NSStackView stackViewWithViews:@[_downloadButton,
        [NSTextField labelWithString:@"JPEG quality (%)"], _quality]];
    downloadControls.spacing = 8;
    _downloadStatus = [NSTextField labelWithString:@"Choose NASA images to download and prepare as tiled TIFFs."];
    _downloadStatus.textColor = NSColor.secondaryLabelColor;

    _feedback = [NSTextField wrappingLabelWithString:@""];
    _feedback.maximumNumberOfLines = 3;
    _feedback.textColor = NSColor.systemRedColor;
    [_feedback setContentCompressionResistancePriority:NSLayoutPriorityDefaultLow
        forOrientation:NSLayoutConstraintOrientationHorizontal];

    NSButton *cancel = [NSButton buttonWithTitle:@"Cancel" target:self action:@selector(cancel:)];
    cancel.keyEquivalent = @"\e";
    _saveButton = [NSButton buttonWithTitle:@"Save" target:self action:@selector(save:)];
    _saveButton.keyEquivalent = @"\r";
    NSView *spacer = [NSView new];
    NSStackView *actions = [NSStackView stackViewWithViews:@[spacer, cancel, _saveButton]];
    actions.spacing = 8;
    NSStackView *layout = [NSStackView stackViewWithViews:@[grid, photoHeader, scroll,
        photoButtons, downloadControls, _downloadStatus, _feedback, actions]];
    layout.orientation = NSUserInterfaceLayoutOrientationVertical;
    layout.alignment = NSLayoutAttributeLeading;
    layout.spacing = 11;
    layout.translatesAutoresizingMaskIntoConstraints = NO;
    [_panel.contentView addSubview:layout];
    [NSLayoutConstraint activateConstraints:@[
        [layout.leadingAnchor constraintEqualToAnchor:_panel.contentView.leadingAnchor constant:20],
        [layout.trailingAnchor constraintEqualToAnchor:_panel.contentView.trailingAnchor constant:-20],
        [layout.topAnchor constraintEqualToAnchor:_panel.contentView.topAnchor constant:18],
        [layout.bottomAnchor constraintEqualToAnchor:_panel.contentView.bottomAnchor constant:-16],
        [scroll.widthAnchor constraintEqualToAnchor:layout.widthAnchor],
        [_feedback.widthAnchor constraintEqualToAnchor:layout.widthAnchor],
        [actions.widthAnchor constraintEqualToAnchor:layout.widthAnchor],
    ]];
    return self;
}

- (void)dealloc {
    [_downloadTimer invalidate];
    roman_drop_download(_download);
}

- (void)downloadPhotos:(id)sender {
    if (_download) {
        roman_stop_download(_download);
        _downloadButton.enabled = NO;
        return;
    }
    NSScanner *scanner = [NSScanner scannerWithString:_quality.currentEditor.string ?: _quality.stringValue];
    NSInteger quality;
    if (![scanner scanInteger:&quality] || !scanner.isAtEnd || quality < 0 || quality > 100) {
        _feedback.stringValue = @"Enter a JPEG quality from 0 to 100.";
        [_panel makeFirstResponder:_quality];
        return;
    }
    NSDictionary *catalogReply = readReply(roman_download_catalog());
    _catalog = catalogReply[@"value"];
    if (!_catalog) {
        _feedback.stringValue = catalogReply[@"error"];
        return;
    }
    NSAlert *picker = [NSAlert new];
    picker.messageText = @"Download NASA photos";
    picker.informativeText = @"Choose the JPEGs to download and prepare as tiled TIFFs.";
    _confirmDownload = [picker addButtonWithTitle:@"Download Selected"];
    [picker addButtonWithTitle:@"Cancel"];
    _photoChecks = [NSMutableArray array];
    NSMutableArray *rows = [NSMutableArray arrayWithObject:@[
        [NSTextField labelWithString:@"Photo / object"],
        [NSTextField labelWithString:@"Resolution (px)"],
        [NSTextField labelWithString:@"JPEG size"]]];
    for (NSDictionary *entry in _catalog) {
        NSDictionary *photo = entry[@"photo"];
        NSButton *check = [NSButton checkboxWithTitle:photo[@"title"] target:self action:@selector(updateDownloadTotal:)];
        [_photoChecks addObject:check];
        NSTextField *object = [NSTextField labelWithString:photo[@"object"]];
        object.font = [NSFont systemFontOfSize:NSFont.smallSystemFontSize];
        object.textColor = NSColor.secondaryLabelColor;
        NSStackView *name = [NSStackView stackViewWithViews:@[check, object]];
        name.orientation = NSUserInterfaceLayoutOrientationVertical;
        name.alignment = NSLayoutAttributeLeading;
        name.spacing = 2;
        NSString *resolution = [NSString stringWithFormat:@"%@ × %@", photo[@"width"], photo[@"height"]];
        [rows addObject:@[name, [NSTextField labelWithString:resolution], [NSTextField labelWithString:entry[@"size"]]]];
    }
    NSGridView *grid = [NSGridView gridViewWithViews:rows];
    grid.rowSpacing = 9;
    grid.columnSpacing = 15;
    for (NSInteger column = 0; column < grid.numberOfColumns; column++) {
        [grid columnAtIndex:column].xPlacement = NSGridCellPlacementLeading;
    }
    _downloadTotal = [NSTextField labelWithString:@""];
    NSStackView *content = [NSStackView stackViewWithViews:@[grid, _downloadTotal]];
    content.orientation = NSUserInterfaceLayoutOrientationVertical;
    content.alignment = NSLayoutAttributeLeading;
    content.spacing = 12;
    [self updateDownloadTotal:nil];
    NSSize size = content.fittingSize;
    content.frame = NSMakeRect(0, 0, size.width, size.height);
    [picker setAccessoryView:content];
    if ([picker runModal] == NSAlertFirstButtonReturn) {
        NSMutableArray *selected = [NSMutableArray array];
        for (NSUInteger index = 0; index < _photoChecks.count; index++) {
            if (_photoChecks[index].state == NSControlStateValueOn) {
                [selected addObject:_catalog[index][@"photo"][@"id"]];
            }
        }
        [self startDownload:selected quality:(uint8_t)quality];
    }
    _catalog = nil;
    _photoChecks = nil;
    _confirmDownload = nil;
    _downloadTotal = nil;
}

- (void)updateDownloadTotal:(id)sender {
    NSUInteger count = 0;
    long long bytes = 0;
    for (NSUInteger i = 0; i < _photoChecks.count; i++) {
        if (_photoChecks[i].state == NSControlStateValueOn) {
            count++;
            bytes += [_catalog[i][@"photo"][@"bytes"] longLongValue];
        }
    }
    NSString *size = [NSByteCountFormatter stringFromByteCount:bytes countStyle:NSByteCountFormatterCountStyleDecimal];
    _downloadTotal.stringValue = [NSString stringWithFormat:@"%lu selected · %@ total", (unsigned long)count, size];
    _confirmDownload.enabled = count > 0;
}

- (void)startDownload:(NSArray<NSString *> *)photos quality:(uint8_t)quality {
    NSData *data = [NSJSONSerialization dataWithJSONObject:photos options:0 error:nil];
    NSString *selected = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    NSDictionary *reply = readReply(roman_start_download(_photoFolder.fileSystemRepresentation,
        quality, selected.UTF8String, &_download));
    _feedback.stringValue = reply[@"error"] ?: @"";
    if (!_download) return;
    _downloadButton.title = @"Stop Download";
    _saveButton.enabled = NO;
    _quality.enabled = NO;
    _downloadStatus.stringValue = @"Starting NASA download…";
    __weak DeepSkyGlideOptions *weakSelf = self;
    _downloadTimer = [NSTimer scheduledTimerWithTimeInterval:0.3 repeats:YES block:^(NSTimer *timer) {
        [weakSelf checkDownload];
    }];
}

- (void)checkDownload {
    NSDictionary *reply = readReply(roman_poll_download(_download));
    NSDictionary *status = [reply[@"value"] isKindOfClass:NSDictionary.class] ? reply[@"value"] : nil;
    if (status[@"message"]) {
        _downloadStatus.stringValue = status[@"message"];
        return;
    }
    [_downloadTimer invalidate];
    _downloadTimer = nil;
    roman_drop_download(_download);
    _download = NULL;
    _downloadButton.title = @"Download from NASA…";
    _downloadButton.enabled = YES;
    _saveButton.enabled = YES;
    _quality.enabled = YES;
    if (status[@"folder"]) {
        _photoFolder = status[@"folder"];
        [self showPhotosSelecting:-1];
        _downloadStatus.stringValue = @"NASA photos are ready. Save to use this folder.";
    } else {
        _feedback.stringValue = reply[@"error"] ?: @"";
        _downloadStatus.stringValue = reply[@"error"] ? @"Download failed." : @"Download stopped.";
    }
}

- (NSPanel *)loadPanel {
    NSDictionary *reply = readReply(roman_read_settings(false));
    NSDictionary *settings = reply[@"value"];
    _feedback.stringValue = reply[@"error"] ?: @"";
    if (!settings) {
        settings = readReply(roman_read_settings(true))[@"value"];
    }
    for (NSUInteger i = 0; i < _keys.count; i++) {
        _fields[i].stringValue = [settings[_keys[i]] stringValue] ?: @"";
    }
    _photos = [settings[@"photos"] mutableCopy] ?: [NSMutableArray array];
    _photoFolder = [settings[@"photo_folder"] isKindOfClass:NSString.class] ? settings[@"photo_folder"] : nil;
    [self showPhotosSelecting:-1];
    return _panel;
}

- (NSInteger)numberOfRowsInTableView:(NSTableView *)tableView { return _photoFolder ? 1 : _photos.count; }

- (NSView *)tableView:(NSTableView *)tableView viewForTableColumn:(NSTableColumn *)column row:(NSInteger)row {
    NSString *path = _photoFolder ?: _photos[row];
    NSString *name = _photoFolder ? [@"Folder  " stringByAppendingString:path] : path.lastPathComponent;
    NSTextField *label = [NSTextField labelWithString:name];
    label.lineBreakMode = NSLineBreakByTruncatingMiddle;
    label.toolTip = path;
    return label;
}

- (void)tableViewSelectionDidChange:(NSNotification *)notification {
    [self updatePhotoButtons];
}

- (void)updatePhotoButtons {
    NSInteger row = _table.selectedRow;
    _remove.enabled = !_photoFolder && row >= 0;
    _up.enabled = !_photoFolder && row > 0;
    _down.enabled = !_photoFolder && row >= 0 && row + 1 < (NSInteger)_photos.count;
}

- (void)showPhotosSelecting:(NSInteger)row {
    [_table reloadData];
    if (row >= 0 && row < (NSInteger)_photos.count) {
        [_table selectRowIndexes:[NSIndexSet indexSetWithIndex:row] byExtendingSelection:NO];
        [_table scrollRowToVisible:row];
    } else {
        [_table deselectAll:nil];
    }
    [self updatePhotoButtons];
}

- (NSURL *)initialPhotoDirectory {
    if (_photoFolder) return [NSURL fileURLWithPath:_photoFolder isDirectory:YES];
    NSArray *pictures = [NSFileManager.defaultManager URLsForDirectory:NSPicturesDirectory inDomains:NSUserDomainMask];
    NSURL *library = [pictures.firstObject URLByAppendingPathComponent:@"Deep Sky Glide" isDirectory:YES];
    return library && [NSFileManager.defaultManager fileExistsAtPath:library.path]
        ? library : pictures.firstObject;
}

- (void)chooseFolder:(id)sender {
    NSOpenPanel *picker = [NSOpenPanel openPanel];
    picker.canChooseFiles = NO;
    picker.canChooseDirectories = YES;
    picker.directoryURL = [self initialPhotoDirectory];
    if ([picker runModal] != NSModalResponseOK) return;
    _photoFolder = picker.URL.path;
    [self showPhotosSelecting:-1];
}

- (void)addPhotos:(id)sender {
    NSOpenPanel *picker = [NSOpenPanel openPanel];
    picker.allowedContentTypes = @[UTTypeTIFF];
    picker.allowsMultipleSelection = YES;
    picker.directoryURL = [self initialPhotoDirectory];
    if ([picker runModal] != NSModalResponseOK) return;
    if (_photoFolder) {
        [_photos removeAllObjects];
        _photoFolder = nil;
    }
    for (NSURL *url in picker.URLs) {
        if (![_photos containsObject:url.path]) [_photos addObject:url.path];
    }
    [self showPhotosSelecting:_photos.count - 1];
}

- (void)removePhoto:(id)sender {
    NSInteger row = _table.selectedRow;
    if (row < 0) return;
    [_photos removeObjectAtIndex:row];
    [self showPhotosSelecting:MIN(row, (NSInteger)_photos.count - 1)];
}

- (void)movePhoto:(id)sender {
    NSInteger from = _table.selectedRow;
    NSInteger to = from + (sender == _up ? -1 : 1);
    if (from < 0 || to < 0 || to >= (NSInteger)_photos.count) return;
    [_photos exchangeObjectAtIndex:from withObjectAtIndex:to];
    [self showPhotosSelecting:to];
}

- (void)useDemo:(id)sender {
    NSArray *demo = readReply(roman_read_settings(true))[@"value"][@"photos"];
    if (!demo) return;
    _photoFolder = nil;
    _photos = [demo mutableCopy];
    [self showPhotosSelecting:0];
}

- (void)save:(id)sender {
    NSMutableDictionary *settings = [@{@"photos": _photos} mutableCopy];
    if (_photoFolder) settings[@"photo_folder"] = _photoFolder;
    for (NSUInteger i = 0; i < _keys.count; i++) {
        NSString *text = _fields[i].currentEditor.string ?: _fields[i].stringValue;
        NSString *input = [text stringByReplacingOccurrencesOfString:@"," withString:@"."];
        NSScanner *scanner = [NSScanner scannerWithString:input];
        double value = 0;
        if (![scanner scanDouble:&value] || !scanner.isAtEnd || !isfinite(value)
            || (i == 3 && (value < 1 || value > UINT32_MAX || value != floor(value)))) {
            _feedback.stringValue = @"Enter a number in each playback setting.";
            [_panel makeFirstResponder:_fields[i]];
            return;
        }
        settings[_keys[i]] = i == 3 ? @((unsigned int)value) : @(value);
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:settings options:0 error:nil];
    NSString *json = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    NSDictionary *reply = readReply(roman_save_settings(json.UTF8String, _assets.fileSystemRepresentation));
    if (reply[@"error"]) {
        _feedback.stringValue = reply[@"error"];
        return;
    }
    [self cancel:nil];
    _didSave();
}

- (void)cancel:(id)sender {
    if (_download) {
        roman_stop_download(_download);
        _downloadButton.enabled = NO;
        return;
    }
    if (_panel.sheetParent) {
        [_panel.sheetParent endSheet:_panel];
    } else {
        [NSApp endSheet:_panel];
    }
}

@end
