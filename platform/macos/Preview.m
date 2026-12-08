#import <AppKit/AppKit.h>
#import <ScreenSaver/ScreenSaver.h>

@interface ScreenSaverView (DeepSkyGlidePreview)
- (void)nextPhoto;
@end

@interface Preview : NSObject <NSApplicationDelegate>
@property NSWindow *window;
@property ScreenSaverView *saver;
@end

@implementation Preview

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    NSString *directory = NSBundle.mainBundle.bundlePath.stringByDeletingLastPathComponent;
    NSBundle *bundle = [NSBundle bundleWithPath:[directory stringByAppendingPathComponent:@"Deep Sky Glide.saver"]];
    Class type = bundle.principalClass;
    if (!type || ![type isSubclassOfClass:ScreenSaverView.class]) {
        NSAlert *error = [NSAlert new];
        error.messageText = @"Place Deep Sky Glide Preview next to Deep Sky Glide.saver.";
        [error runModal];
        [NSApp terminate:nil];
        return;
    }

    NSRect viewport = NSMakeRect(0, 0, 1120, 700);
    self.saver = [[type alloc] initWithFrame:viewport isPreview:YES];
    self.window = [[NSWindow alloc] initWithContentRect:viewport styleMask:
        NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable |
        NSWindowStyleMaskResizable backing:NSBackingStoreBuffered defer:NO];
    self.window.title = @"Deep Sky Glide";
    self.window.collectionBehavior = NSWindowCollectionBehaviorFullScreenPrimary;
    self.window.contentView = self.saver;

    NSMenu *main = [NSMenu new], *app = [NSMenu new], *view = [NSMenu new];
    [[main addItemWithTitle:@"Deep Sky Glide" action:NULL keyEquivalent:@""] setSubmenu:app];
    [[main addItemWithTitle:@"View" action:NULL keyEquivalent:@""] setSubmenu:view];
    [app addItemWithTitle:@"Settings…" action:@selector(settings:) keyEquivalent:@","].target = self;
    [app addItemWithTitle:@"Quit Deep Sky Glide" action:@selector(terminate:) keyEquivalent:@"q"];
    NSMenuItem *next = [view addItemWithTitle:@"Next photo" action:@selector(next:) keyEquivalent:@"n"];
    next.keyEquivalentModifierMask = 0;
    next.target = self;
    [view addItemWithTitle:@"Enter Full Screen" action:@selector(toggleFullScreen:) keyEquivalent:@"f"]
        .keyEquivalentModifierMask = NSEventModifierFlagCommand | NSEventModifierFlagControl;
    NSApp.mainMenu = main;
    [self.window center];
    [self.window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
    [self.saver startAnimation];
}

- (void)settings:(id)sender { [self.window beginSheet:self.saver.configureSheet completionHandler:nil]; }
- (void)next:(id)sender { if ([self.saver respondsToSelector:@selector(nextPhoto)]) [self.saver nextPhoto]; }
- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)sender { return YES; }
- (void)applicationWillTerminate:(NSNotification *)notification { [self.saver stopAnimation]; }
@end

int main(void) {
    @autoreleasepool {
        NSApplication *app = NSApplication.sharedApplication;
        Preview *preview = [Preview new];
        app.delegate = preview;
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        [app run];
    }
    return 0;
}
