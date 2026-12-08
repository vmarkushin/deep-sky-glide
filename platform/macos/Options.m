#import "Options.h"
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdbool.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

extern char *roman_read_settings(bool defaults);
extern char *roman_save_settings(const char *data, const char *assets);
extern void roman_free_settings(char *reply);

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
}

- (instancetype)initWithAssets:(NSString *)assets didSave:(void (^)(void))didSave {
    if (!(self = [super init])) return nil;
    _assets = [assets copy];
    _didSave = [didSave copy];
    _keys = @[@"speed", @"photo_seconds", @"fade_seconds", @"frames_per_second"];
    NSArray *titles = @[@"Flight speed (×)", @"Time per photo (seconds)",
                        @"Transition (seconds)", @"Frame rate (fps)"];
    NSArray *ranges = @[@"0.25–2", @"2–3600", @"0.5–30", @""];
    _panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 530, 421)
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

    _feedback = [NSTextField wrappingLabelWithString:@""];
    _feedback.maximumNumberOfLines = 3;
    _feedback.textColor = NSColor.systemRedColor;
    [_feedback setContentCompressionResistancePriority:NSLayoutPriorityDefaultLow
        forOrientation:NSLayoutConstraintOrientationHorizontal];

    NSButton *cancel = [NSButton buttonWithTitle:@"Cancel" target:self action:@selector(cancel:)];
    cancel.keyEquivalent = @"\e";
    NSButton *save = [NSButton buttonWithTitle:@"Save" target:self action:@selector(save:)];
    save.keyEquivalent = @"\r";
    NSView *spacer = [NSView new];
    NSStackView *actions = [NSStackView stackViewWithViews:@[spacer, cancel, save]];
    actions.spacing = 8;
    NSStackView *layout = [NSStackView stackViewWithViews:@[grid, photoHeader, scroll,
        photoButtons, _feedback, actions]];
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
    if (_panel.sheetParent) {
        [_panel.sheetParent endSheet:_panel];
    } else {
        [NSApp endSheet:_panel];
    }
}

@end
