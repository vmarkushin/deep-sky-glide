#import <AppKit/AppKit.h>
#import <ScreenSaver/ScreenSaver.h>
#import <math.h>
#import <stdbool.h>
#import <stdint.h>

extern void *roman_create(void *view, const char *assets, uint32_t width, uint32_t height,
                          double pointsWidth, double pointsHeight);
extern bool roman_frame(void *player, uint32_t width, uint32_t height,
                        double pointsWidth, double pointsHeight);
extern void roman_next(void *player);
extern void roman_drop(void *player);
extern bool roman_edit_settings(void);
extern double roman_interval(void);

@interface DeepSkyGlideView : ScreenSaverView
- (void)nextPhoto;
@end

@implementation DeepSkyGlideView {
    void *_player;
    NSView *_canvas;
    BOOL _failed;
    NSPanel *_settings;
}

- (instancetype)initWithFrame:(NSRect)frame isPreview:(BOOL)preview {
    self = [super initWithFrame:frame isPreview:preview];
    if (self) {
        self.animationTimeInterval = roman_interval();
        self.wantsLayer = YES;
        self.layer.backgroundColor = NSColor.blackColor.CGColor;
        _canvas = [[NSView alloc] initWithFrame:self.bounds];
        _canvas.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
        [self addSubview:_canvas];
    }
    return self;
}

- (void)startAnimation {
    _failed = NO;
    [super startAnimation];
}

- (void)stopAnimation {
    [super stopAnimation];
    roman_drop(_player);
    _player = NULL;
}

- (void)dealloc { roman_drop(_player); }

- (void)animateOneFrame {
    if (_failed || !_canvas.window) return;
    NSSize points = _canvas.bounds.size;
    NSSize pixels = [_canvas convertSizeToBacking:points];
    if (pixels.width < 1 || pixels.height < 1) return;
    uint32_t width = (uint32_t)llround(pixels.width);
    uint32_t height = (uint32_t)llround(pixels.height);
    if (!_player) {
        NSString *assets = [[[NSBundle bundleForClass:self.class] resourcePath] stringByAppendingPathComponent:@"Assets"];
        _player = roman_create((__bridge void *)_canvas, assets.fileSystemRepresentation, width, height,
                               points.width, points.height);
    }
    _failed = !_player || !roman_frame(_player, width, height, points.width, points.height);
}

- (void)nextPhoto { roman_next(_player); }
- (BOOL)hasConfigureSheet { return YES; }

- (NSWindow *)configureSheet {
    if (_settings) return _settings;
    _settings = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 340, 126)
        styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    _settings.title = @"Deep Sky Glide Settings";
    NSTextField *label = [NSTextField wrappingLabelWithString:
        @"Set the photo list, flight speed, and transition duration. Changes take effect the next time the saver starts."];
    label.frame = NSMakeRect(20, 52, 300, 54);
    [_settings.contentView addSubview:label];
    NSButton *edit = [NSButton buttonWithTitle:@"Edit settings…" target:self action:@selector(editSettings:)];
    edit.frame = NSMakeRect(17, 14, 137, 30);
    [_settings.contentView addSubview:edit];
    NSButton *done = [NSButton buttonWithTitle:@"Done" target:self action:@selector(closeSettings:)];
    done.frame = NSMakeRect(231, 14, 90, 30);
    done.keyEquivalent = @"\r";
    [_settings.contentView addSubview:done];
    return _settings;
}

- (void)editSettings:(id)sender { if (!roman_edit_settings()) NSBeep(); }
- (void)closeSettings:(id)sender { [_settings.sheetParent endSheet:_settings]; }
@end
