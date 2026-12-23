/*
 * Headless macOS < 200 LOC spike for VER-SURF-36 / t-pn04-ime-dpi-spike.
 * Tests NSTextInputClient preedit/commit/surrogate guards, 1x-DPI CoreText
 * rasterization (ASCII + CJK fallback), and NSAccessibility/AccessKit throttle.
 */
#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>
#import <CoreText/CoreText.h>
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

@interface SrxImeSpikeView : NSView <NSTextInputClient>
@property (nonatomic, strong) NSMutableString *buffer;
@property (nonatomic, strong) NSString *marked;
@property (nonatomic) NSRange markedRangeValue;
@property (nonatomic) NSRange selectedRangeValue;
@property (nonatomic) NSUInteger bufferRev;
@property (nonatomic) BOOL imeEnabled;
@property (nonatomic) uint64_t lastStreamMs;
@property (nonatomic) BOOL hasStream;
@property (nonatomic) uint32_t a11yCommits;
@end

@implementation SrxImeSpikeView
- (instancetype)initWithFrame:(NSRect)frame {
    self = [super initWithFrame:frame];
    if (self) {
        _buffer = [NSMutableString string];
        _marked = @"";
        _markedRangeValue = NSMakeRange(NSNotFound, 0);
        _selectedRangeValue = NSMakeRange(0, 0);
        _imeEnabled = YES;
    }
    return self;
}
- (BOOL)isValidUtf16Boundary:(NSUInteger)off {
    if (off > _buffer.length) return NO;
    if (off > 0 && off < _buffer.length) {
        unichar prev = [_buffer characterAtIndex:off - 1];
        unichar cur = [_buffer characterAtIndex:off];
        if (prev >= 0xD800 && prev <= 0xDBFF && cur >= 0xDC00 && cur <= 0xDFFF) return NO;
    }
    return YES;
}
- (void)insertText:(id)string replacementRange:(NSRange)replacementRange {
    (void)replacementRange;
    NSString *s = [string isKindOfClass:[NSAttributedString class]] ? [(NSAttributedString *)string string] : (NSString *)string;
    [_buffer appendString:s];
    _marked = @"";
    _markedRangeValue = NSMakeRange(NSNotFound, 0);
    _selectedRangeValue = NSMakeRange(_buffer.length, 0);
    _bufferRev += 1;
}
- (void)setMarkedText:(id)string selectedRange:(NSRange)selectedRange replacementRange:(NSRange)replacementRange {
    (void)replacementRange;
    if (!_imeEnabled) {
        _marked = @"";
        _markedRangeValue = NSMakeRange(NSNotFound, 0);
        return;
    }
    NSString *s = [string isKindOfClass:[NSAttributedString class]] ? [(NSAttributedString *)string string] : (NSString *)string;
    _marked = [s copy];
    _markedRangeValue = s.length > 0 ? NSMakeRange(_buffer.length, s.length) : NSMakeRange(NSNotFound, 0);
    _selectedRangeValue = selectedRange;
}
- (void)unmarkText { _marked = @""; _markedRangeValue = NSMakeRange(NSNotFound, 0); }
- (NSRange)selectedRange { return _selectedRangeValue; }
- (NSRange)markedRange { return _markedRangeValue; }
- (BOOL)hasMarkedText { return _markedRangeValue.location != NSNotFound; }
- (nullable NSAttributedString *)attributedSubstringForProposedRange:(NSRange)range actualRange:(nullable NSRangePointer)actualRange {
    (void)actualRange;
    if (NSMaxRange(range) > _buffer.length) return nil;
    return [[NSAttributedString alloc] initWithString:[_buffer substringWithRange:range]];
}
- (NSArray<NSAttributedStringKey> *)validAttributesForMarkedText { return @[]; }
- (NSRect)firstRectForCharacterRange:(NSRange)range actualRange:(nullable NSRangePointer)actualRange {
    (void)actualRange;
    if (![self isValidUtf16Boundary:range.location] || ![self isValidUtf16Boundary:NSMaxRange(range)]) {
        return NSZeroRect;
    }
    return NSMakeRect((CGFloat)range.location * 8.0, 0.0, (CGFloat)(range.length > 0 ? range.length : 1) * 8.0, 16.0);
}
- (NSUInteger)characterIndexForPoint:(NSPoint)point { (void)point; return 0; }
- (void)doCommandBySelector:(SEL)selector { (void)selector; }
- (NSAccessibilityRole)accessibilityRole { return NSAccessibilityTextAreaRole; }
- (id)accessibilityValue { return [_buffer copy]; }
- (NSRange)accessibilitySelectedTextRange { return _selectedRangeValue; }
- (BOOL)pushA11yInput { _a11yCommits += 1; return YES; }
- (BOOL)pushA11yStreamAtMs:(uint64_t)nowMs {
    if (!_hasStream || nowMs >= _lastStreamMs + 67u) {
        _hasStream = YES;
        _lastStreamMs = nowMs;
        _a11yCommits += 1;
        return YES;
    }
    return NO;
}
@end

static uint8_t raster_1x_peak(CTFontRef base, CFStringRef text, size_t *out_ink, double *out_adv) {
    const size_t W = 32, H = 24;
    uint8_t pixels[32 * 24] = {0};
    CGColorSpaceRef cs = CGColorSpaceCreateDeviceGray();
    CGContextRef ctx = CGBitmapContextCreate(pixels, W, H, 8, W, cs, (CGBitmapInfo)kCGImageAlphaNone);
    assert(ctx != NULL);
    CGContextSetShouldAntialias(ctx, true);
    CGContextSetShouldSmoothFonts(ctx, false);
    CGContextSetGrayFillColor(ctx, 1.0, 1.0);
    CTFontRef font = CTFontCreateForString(base, text, CFRangeMake(0, CFStringGetLength(text)));
    assert(font != NULL);
    CFDictionaryRef attrs = (__bridge CFDictionaryRef)@{(__bridge NSString *)kCTFontAttributeName: (__bridge id)font,
        (__bridge NSString *)kCTForegroundColorFromContextAttributeName: @YES};
    CFAttributedStringRef astr = CFAttributedStringCreate(kCFAllocatorDefault, text, attrs);
    CTLineRef line = CTLineCreateWithAttributedString(astr);
    *out_adv = CTLineGetTypographicBounds(line, NULL, NULL, NULL);
    CGContextSetTextPosition(ctx, 2.0, 6.0);
    CTLineDraw(line, ctx);
    uint8_t peak = 0;
    size_t ink = 0;
    for (size_t i = 0; i < W * H; ++i) {
        if (pixels[i] > 0) ink += 1;
        if (pixels[i] > peak) peak = pixels[i];
    }
    *out_ink = ink;
    CFRelease(line);
    CFRelease(astr);
    CFRelease(font);
    CGContextRelease(ctx);
    CGColorSpaceRelease(cs);
    return peak;
}

int main(void) {
    @autoreleasepool {
        SrxImeSpikeView *view = [[SrxImeSpikeView alloc] initWithFrame:NSMakeRect(0, 0, 320, 40)];
        [view setMarkedText:@"にほんご" selectedRange:NSMakeRange(4, 0) replacementRange:NSMakeRange(NSNotFound, 0)];
        assert([view hasMarkedText] && view.markedRange.location == 0 && view.markedRange.length == 4);
        assert(view.bufferRev == 0);
        view.imeEnabled = NO;
        [view setMarkedText:@"あ" selectedRange:NSMakeRange(1, 0) replacementRange:NSMakeRange(NSNotFound, 0)];
        assert(![view hasMarkedText] && view.bufferRev == 0);
        view.imeEnabled = YES;
        [view insertText:@"日本語" replacementRange:NSMakeRange(NSNotFound, 0)];
        assert(![view hasMarkedText] && view.bufferRev == 1);
        assert(view.buffer.length == 3);
        assert(strlen(view.buffer.UTF8String) == 9);

        [view insertText:@"🚀" replacementRange:NSMakeRange(NSNotFound, 0)];
        assert(view.buffer.length == 5);
        NSRect bad = [view firstRectForCharacterRange:NSMakeRange(4, 1) actualRange:NULL];
        NSRect good = [view firstRectForCharacterRange:NSMakeRange(0, 1) actualRange:NULL];
        assert(NSEqualRects(bad, NSZeroRect) && good.size.width > 0 && good.size.height > 0);

        CTFontRef menlo = CTFontCreateWithName(CFSTR("Menlo"), 12.0, NULL);
        assert(menlo != NULL);
        CFStringRef samples[4] = {CFSTR("M"), CFSTR("g"), CFSTR("_"), CFSTR("日")};
        uint8_t min_peak = 255;
        for (int i = 0; i < 4; ++i) {
            size_t ink = 0;
            double adv = 0.0;
            uint8_t peak = raster_1x_peak(menlo, samples[i], &ink, &adv);
            assert(ink > 0 && peak >= 200 && adv >= 6.0);
            if (peak < min_peak) min_peak = peak;
        }
        CFRelease(menlo);

        assert([[view accessibilityRole] isEqualToString:NSAccessibilityTextAreaRole]);
        assert([[view accessibilityValue] isEqualToString:@"日本語🚀"]);
        assert([view accessibilitySelectedTextRange].location == 5);
        assert([view pushA11yInput]);
        assert([view pushA11yStreamAtMs:10]);
        assert(![view pushA11yStreamAtMs:20]);
        assert([view pushA11yStreamAtMs:77]);
        assert(view.a11yCommits == 3);

        printf("PASS: probes/os-leaf/macos_spike.m (ime=ok utf16=5 min_peak_1x=%u a11y=%u)\n",
               (unsigned)min_peak, (unsigned)view.a11yCommits);
    }
    return 0;
}
