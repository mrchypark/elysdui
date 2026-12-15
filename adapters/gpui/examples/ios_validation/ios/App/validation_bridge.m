#import <UIKit/UIKit.h>

static NSString *SDUIValidationState;
static NSString *SDUIValidationPublishedState;
static BOOL SDUIValidationGeometryRequested;
static NSDictionary *SDUIValidationGeometryError;
static void SDUIValidationPublish(void);
static UILabel *SDUIValidationLabel;

static UIWindow *SDUIValidationWindow(void) {
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (![scene isKindOfClass:UIWindowScene.class]) {
            continue;
        }
        for (UIWindow *window in ((UIWindowScene *)scene).windows) {
            if (window.isKeyWindow) {
                return window;
            }
        }
    }
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if ([scene isKindOfClass:UIWindowScene.class]) {
            return ((UIWindowScene *)scene).windows.firstObject;
        }
    }
    return nil;
}

// This environment switch is confined to the validation host.
static void SDUIValidationRequestGeometry(UIWindow *window) {
    NSString *orientation = NSProcessInfo.processInfo.environment[@"SDUI_VALIDATION_ORIENTATION"];
    if (SDUIValidationGeometryRequested || !window.windowScene ||
        ![@[@"portrait", @"landscape"] containsObject:orientation ?: @""]) return;
    SDUIValidationGeometryRequested = YES;
    [window.rootViewController setNeedsUpdateOfSupportedInterfaceOrientations];
    UIInterfaceOrientationMask mask = [orientation isEqual:@"landscape"]
        ? UIInterfaceOrientationMaskLandscapeLeft : UIInterfaceOrientationMaskPortrait;
    UIWindowSceneGeometryPreferencesIOS *preferences = [[UIWindowSceneGeometryPreferencesIOS alloc]
        initWithInterfaceOrientations:mask];
    [window.windowScene requestGeometryUpdateWithPreferences:preferences errorHandler:^(NSError *error) {
        SDUIValidationGeometryError = @{@"domain":error.domain, @"code":@(error.code), @"message":error.localizedDescription};
        dispatch_async(dispatch_get_main_queue(), ^{ SDUIValidationPublish(); });
    }];
}

static UIView *SDUIValidationFirstResponder(UIView *view) {
    if (view.isFirstResponder) {
        return view;
    }
    for (UIView *subview in view.subviews) {
        UIView *responder = SDUIValidationFirstResponder(subview);
        if (responder) {
            return responder;
        }
    }
    return nil;
}

static id SDUIValidationRange(id<UITextInput> input, UITextRange *range) {
    if (!range) {
        return NSNull.null;
    }
    NSInteger location = [input offsetFromPosition:input.beginningOfDocument toPosition:range.start];
    NSInteger end = [input offsetFromPosition:input.beginningOfDocument toPosition:range.end];
    return @{ @"location": @(location), @"length": @(MAX(0, end - location)) };
}

static NSDictionary *SDUIValidationInputTraits(void) {
    UIView *responder = SDUIValidationFirstResponder(SDUIValidationWindow());
    if (![responder conformsToProtocol:@protocol(UITextInput)]) {
        return @{};
    }
    id<UITextInput> input = (id<UITextInput>)responder;
    NSString *text = [responder respondsToSelector:@selector(text)] ? [responder valueForKey:@"text"] : @"";
    NSString *className = NSStringFromClass(responder.class) ?: @"";
    return @{
        // Keep these failure-only-test diagnostics next to the public UIKit
        // range. They establish whether the same hidden GPUI proxy is still
        // first responder when a selection later resets.
        @"responder_class": className,
        @"responder_identity": [NSString stringWithFormat:@"%p", responder],
        @"proxy_first_responder": @([className isEqualToString:@"GPUITextInputView"]),
        @"text_utf16": @(text.length),
        @"text": ([responder respondsToSelector:@selector(isSecureTextEntry)] && input.secureTextEntry) ? @"" : (text ?: @""),
        @"editable": @([responder respondsToSelector:@selector(isEditable)] && [(UITextView *)responder isEditable]),
        @"secure": @([responder respondsToSelector:@selector(isSecureTextEntry)] && input.secureTextEntry),
        @"keyboard_type": @([responder respondsToSelector:@selector(keyboardType)] ? input.keyboardType : UIKeyboardTypeDefault),
        @"content_type": ([responder respondsToSelector:@selector(textContentType)] ? input.textContentType : nil) ?: @"",
        @"suppressed_keyboard": @([responder respondsToSelector:@selector(inputView)] && responder.inputView != nil && responder.inputView.bounds.size.height == 0),
        @"return_key": @([responder respondsToSelector:@selector(returnKeyType)] ? input.returnKeyType : UIReturnKeyDefault),
        @"autocorrect": @([responder respondsToSelector:@selector(autocorrectionType)] ? input.autocorrectionType : UITextAutocorrectionTypeDefault),
        @"autocapitalize": @([responder respondsToSelector:@selector(autocapitalizationType)] ? input.autocapitalizationType : UITextAutocapitalizationTypeSentences),
        @"spellcheck": @([responder respondsToSelector:@selector(spellCheckingType)] ? input.spellCheckingType : UITextSpellCheckingTypeDefault),
        @"selected_range": SDUIValidationRange(input, input.selectedTextRange),
        @"marked_range": SDUIValidationRange(input, input.markedTextRange),
    };
}

static void SDUIValidationInstallLabel(void) {
    UIWindow *window = SDUIValidationWindow();
    if (!window || SDUIValidationLabel.superview == window) {
        return;
    }

    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 1, 1)];
    label.accessibilityIdentifier = @"sdui.validation.state";
    label.accessibilityLabel = @"SDUI validation state";
    label.isAccessibilityElement = YES;
    label.userInteractionEnabled = NO;
    label.alpha = 1.0;
    label.textColor = UIColor.clearColor;
    label.backgroundColor = UIColor.clearColor;
    [window addSubview:label];
    SDUIValidationLabel = label;
}

static void SDUIValidationPublish(void) {
    SDUIValidationInstallLabel();
    NSData *data = [(SDUIValidationState ?: @"{}") dataUsingEncoding:NSUTF8StringEncoding];
    NSError *error;
    id decoded = [NSJSONSerialization JSONObjectWithData:data options:NSJSONReadingMutableContainers error:&error];
    NSMutableDictionary *state = [decoded isKindOfClass:NSDictionary.class] ? [decoded mutableCopy] : [@{} mutableCopy];
    UIWindow *window = SDUIValidationWindow();
    SDUIValidationRequestGeometry(window);
    UIView *root = window.rootViewController.view;
    CGRect screen = UIScreen.mainScreen.bounds;
    CGRect screenFrame = [root convertRect:root.bounds toCoordinateSpace:window.screen.coordinateSpace];
    NSMutableDictionary *geometry = [@{
        @"screen_frame": @{ @"x": @(screenFrame.origin.x), @"y": @(screenFrame.origin.y),
                            @"width": @(screenFrame.size.width), @"height": @(screenFrame.size.height) },
        @"screen_width": @(screen.size.width), @"screen_height": @(screen.size.height),
        @"window_width": @(window.bounds.size.width), @"window_height": @(window.bounds.size.height),
        @"root_width": @(root.bounds.size.width), @"root_height": @(root.bounds.size.height),
        @"interface_orientation": @(window.windowScene.effectiveGeometry.interfaceOrientation),
        @"device_orientation": @(UIDevice.currentDevice.orientation),
        @"device_orientation_notifications": @(UIDevice.currentDevice.generatesDeviceOrientationNotifications),
        @"application_state": @(UIApplication.sharedApplication.applicationState),
        @"supported_orientations": @(window.rootViewController.supportedInterfaceOrientations),
        @"requested_orientation": NSProcessInfo.processInfo.environment[@"SDUI_VALIDATION_ORIENTATION"] ?: (id)NSNull.null,
        @"request_error": SDUIValidationGeometryError ?: (id)NSNull.null
    } mutableCopy];
    if (@available(iOS 26.0, *)) {
        UIWindowSceneGeometry *effective = window.windowScene.effectiveGeometry;
        CGRect bounds = effective.coordinateSpace.bounds;
        geometry[@"interface_orientation_locked"] = @(effective.interfaceOrientationLocked);
        geometry[@"effective_width"] = @(bounds.size.width);
        geometry[@"effective_height"] = @(bounds.size.height);
    }
    state[@"ios_geometry"] = geometry;
    state[@"ios_input"] = SDUIValidationInputTraits();
    state[@"system_reduce_motion"] = @(UIAccessibilityIsReduceMotionEnabled());
    state[@"camera_available"] = @([UIImagePickerController isSourceTypeAvailable:UIImagePickerControllerSourceTypeCamera]);
    if ([state[@"mode"] isEqual:@"file-picker"]) {
        NSURL *documents = [NSFileManager.defaultManager URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask].firstObject;
        for (NSString *name in @[@"sdui-validation-one.txt", @"sdui-validation-two.txt"]) {
            NSURL *url = [documents URLByAppendingPathComponent:name];
            if (![NSFileManager.defaultManager fileExistsAtPath:url.path]) {
                [@"SDUI document picker fixture\n" writeToURL:url atomically:YES encoding:NSUTF8StringEncoding error:nil];
            }
        }
    }
    id files = state[@"values"][@"settings-input"] ?: state[@"values"][@"file-input"];
    if ([files isKindOfClass:NSArray.class] && [files count] > 0) {
        BOOL exists = YES;
        for (id path in files) {
            exists = exists && [path isKindOfClass:NSString.class] && [path hasPrefix:NSHomeDirectory()] && [NSFileManager.defaultManager fileExistsAtPath:path];
        }
        state[@"selected_file_exists"] = @(exists);
    }
    NSData *encoded = [NSJSONSerialization dataWithJSONObject:state options:0 error:&error];
    NSString *json = encoded ? [[NSString alloc] initWithData:encoded encoding:NSUTF8StringEncoding] : @"{}";
    if ([json isEqualToString:SDUIValidationPublishedState]) return;
    SDUIValidationPublishedState = [json copy];
    if (![state[@"mode"] isEqual:@"catalogue"] || [state[@"completed"] boolValue]) {
        NSURL *documents = [NSFileManager.defaultManager URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask].firstObject;
        [json writeToURL:[documents URLByAppendingPathComponent:@"state.json"] atomically:YES encoding:NSUTF8StringEncoding error:nil];
    }
    SDUIValidationLabel.text = json;
    SDUIValidationLabel.accessibilityValue = json;
}

void sdui_validation_set_state(const char *json) {
    NSString *state = json ? [NSString stringWithUTF8String:json] : @"{}";
    dispatch_async(dispatch_get_main_queue(), ^{
        SDUIValidationState = [state copy];
        SDUIValidationPublish();
    });
}


__attribute__((constructor))
static void SDUIValidationBridgeLoad(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        [UIDevice.currentDevice beginGeneratingDeviceOrientationNotifications];
        [[NSNotificationCenter defaultCenter] addObserverForName:UIDeviceOrientationDidChangeNotification
                                                          object:nil
                                                           queue:NSOperationQueue.mainQueue
                                                      usingBlock:^(__unused NSNotification *note) {
            SDUIValidationPublish();
        }];
        [[NSNotificationCenter defaultCenter] addObserverForName:UIApplicationDidBecomeActiveNotification
                                                          object:nil
                                                           queue:NSOperationQueue.mainQueue
                                                      usingBlock:^(__unused NSNotification *note) {
            SDUIValidationPublish();
        }];
    });
}
