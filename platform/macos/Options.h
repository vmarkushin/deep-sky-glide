#import <AppKit/AppKit.h>

@interface DeepSkyGlideOptions : NSObject
@property (nonatomic, readonly) NSPanel *panel;
- (instancetype)initWithAssets:(NSString *)assets didSave:(void (^)(void))didSave;
- (NSPanel *)loadPanel;
@end
