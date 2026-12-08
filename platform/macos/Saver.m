#import <AppKit/AppKit.h>
#import <ScreenSaver/ScreenSaver.h>
#import <math.h>
#import <stdbool.h>
#import <stdint.h>
#import "Options.h"

extern void *roman_create(void *view, const char *assets, uint32_t width, uint32_t height,
                          double pointsWidth, double pointsHeight);
extern bool roman_frame(void *player, uint32_t width, uint32_t height,
                        double pointsWidth, double pointsHeight);
extern void roman_next(void *player);
extern void roman_drop(void *player);
extern double roman_interval(void);

@interface DeepSkyGlideView : ScreenSaverView
- (void)nextPhoto;
@end

@implementation DeepSkyGlideView {
    void *_player;
    NSView *_canvas;
    BOOL _failed;
    DeepSkyGlideOptions *_settings;
}

- (instancetype)initWithFrame:(NSRect)frame isPreview:(BOOL)preview {
    self = [super initWithFrame:frame isPreview:preview];
    if (self) {
        self.wantsLayer = YES;
        self.layer.backgroundColor = NSColor.blackColor.CGColor;
        _canvas = [[NSView alloc] initWithFrame:self.bounds];
        _canvas.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
        [self addSubview:_canvas];
    }
    return self;
}

- (void)startAnimation {
    self.animationTimeInterval = roman_interval();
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
        NSString *assets = [self assetsPath];
        _player = roman_create((__bridge void *)_canvas, assets.fileSystemRepresentation, width, height,
                               points.width, points.height);
    }
    _failed = !_player || !roman_frame(_player, width, height, points.width, points.height);
}

- (void)nextPhoto { roman_next(_player); }
- (BOOL)hasConfigureSheet { return YES; }

- (NSString *)assetsPath {
    return [[NSBundle bundleForClass:self.class].resourcePath stringByAppendingPathComponent:@"Assets"];
}

- (NSWindow *)configureSheet {
    if (!_settings) {
        __weak DeepSkyGlideView *view = self;
        _settings = [[DeepSkyGlideOptions alloc] initWithAssets:[self assetsPath] didSave:^{
            DeepSkyGlideView *current = view;
            if (!current.isAnimating) return;
            [current stopAnimation];
            [current startAnimation];
        }];
    }
    return [_settings loadPanel];
}
@end
