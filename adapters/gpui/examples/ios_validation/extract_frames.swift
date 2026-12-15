import Foundation
import CoreGraphics
import AVFoundation
import ImageIO

struct MarkerBounds: Decodable { let x, y, width, height: Double }
struct Viewport: Decodable { let width, height: Double }
struct IOSGeometry: Decodable {
    let screen_frame: MarkerBounds?
    let screen_width: Double?
    let screen_height: Double?
}
struct PageState: Decodable {
    let capture_marker: String
    let capture_marker_bounds: MarkerBounds
    let viewport: Viewport
    let ios_geometry: IOSGeometry?
}
struct Page: Decodable { let mark: Double; let name: String; let state: PageState }

func markerRect(_ image: CGImage, _ bounds: MarkerBounds, viewport: Viewport, iosGeometry: IOSGeometry?) -> CGRect? {
    let values = [bounds.x, bounds.y, bounds.width, bounds.height, viewport.width, viewport.height]
    guard values.allSatisfy(\.isFinite), viewport.width > 0, viewport.height > 0,
          bounds.x >= 0, bounds.y >= 0, bounds.width > 0, bounds.height > 0,
          bounds.x + bounds.width <= viewport.width, bounds.y + bounds.height <= viewport.height else { return nil }
    if let iosGeometry {
        guard let frame = iosGeometry.screen_frame, let screenWidth = iosGeometry.screen_width,
              let screenHeight = iosGeometry.screen_height else { return nil }
        let geometry = [frame.x, frame.y, frame.width, frame.height, screenWidth, screenHeight]
        guard geometry.allSatisfy(\.isFinite), screenWidth > 0, screenHeight > 0,
              frame.x >= 0, frame.y >= 0, frame.width > 0, frame.height > 0,
              frame.x + frame.width <= screenWidth, frame.y + frame.height <= screenHeight,
              abs(frame.width - viewport.width) < 0.001, abs(frame.height - viewport.height) < 0.001 else { return nil }
        let xScale = Double(image.width) / screenWidth
        let yScale = Double(image.height) / screenHeight
        guard xScale.isFinite, yScale.isFinite, xScale > 0, abs(xScale - yScale) < 0.001 else { return nil }
        return CGRect(x: (frame.x + bounds.x) * xScale, y: (frame.y + bounds.y + bounds.height / 2) * yScale,
                      width: bounds.width * xScale, height: 1)
    }
    let scale = Double(image.width) / viewport.width
    return CGRect(x: bounds.x * scale, y: (bounds.y + bounds.height / 2) * scale,
                  width: bounds.width * scale, height: 1)
}

func marker(_ image: CGImage, _ bounds: MarkerBounds, viewport: Viewport, iosGeometry: IOSGeometry? = nil) -> String? {
    guard let rect = markerRect(image, bounds, viewport: viewport, iosGeometry: iosGeometry) else { return nil }
    guard rect.minX >= 0, rect.minY >= 0, rect.maxX <= Double(image.width), rect.maxY <= Double(image.height),
          let strip = image.cropping(to: rect) else { return nil }
    var pixels = [UInt8](repeating: 0, count: 64 * 4)
    guard let context = CGContext(data: &pixels, width: 64, height: 1, bitsPerComponent: 8,
        bytesPerRow: 64 * 4, space: CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
    context.interpolationQuality = .none
    context.draw(strip, in: CGRect(x: 0, y: 0, width: 64, height: 1))
    var value: UInt64 = 0
    for bit in 0..<64 {
        let index = bit * 4
        let brightness = (Double(pixels[index]) + Double(pixels[index + 1]) + Double(pixels[index + 2])) / (3 * 255)
        guard brightness < 0.25 || brightness > 0.75 else { return nil }
        value = (value << 1) | (brightness > 0.75 ? 1 : 0)
    }
    return String(format: "%016llx", value)
}

if CommandLine.arguments.contains("--self-test") {
    let expected: UInt64 = 0xfedcba9876543210
    var pixels = [UInt8](repeating: 255, count: 256 * 4 * 4)
    for bit in 0..<64 {
        let color: UInt8 = expected & (1 << (63 - bit)) == 0 ? 0 : 255
        for x in bit * 4..<(bit + 1) * 4 { for y in 0..<4 {
            let index = (y * 256 + x) * 4
            pixels[index] = color; pixels[index + 1] = color; pixels[index + 2] = color
        } }
    }
    let provider = CGDataProvider(data: Data(pixels) as CFData)!
    let bitmap = CGImage(width: 256, height: 4, bitsPerComponent: 8, bitsPerPixel: 32,
        bytesPerRow: 256 * 4, space: CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
        provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)!
    let bounds = MarkerBounds(x: 0, y: 0, width: 256, height: 4)
    precondition(marker(bitmap, bounds, viewport: Viewport(width: 256, height: 4)) == "fedcba9876543210")
    precondition(marker(bitmap, MarkerBounds(x: 0, y: 20, width: 256, height: 4), viewport: Viewport(width: 256, height: 4)) == nil)
    for scale in [2, 3] {
        let screenWidth = 820, screenHeight = 1180
        let width = screenWidth * scale, height = screenHeight * scale
        var pixels = [UInt8](repeating: 255, count: width * height * 4)
        for bit in 0..<64 {
            let color: UInt8 = expected & (1 << (63 - bit)) == 0 ? 0 : 255
            for origin in [(8, 90), (59 + 8, 32 + 90)] {
                let startX = (origin.0 + bit * 4) * scale
                let endX = (origin.0 + (bit + 1) * 4) * scale
                let startY = origin.1 * scale
                let endY = (origin.1 + 4) * scale
                for x in startX..<endX {
                    for y in startY..<endY {
                        let index = (y * width + x) * 4
                        pixels[index] = color; pixels[index + 1] = color; pixels[index + 2] = color
                    }
                }
            }
        }
        let provider = CGDataProvider(data: Data(pixels) as CFData)!
        let image = CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
            provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)!
        let viewport = Viewport(width: 702, height: 1013.5)
        let geometry = IOSGeometry(screen_frame: MarkerBounds(x: 59, y: 32, width: 702, height: 1013.5),
                                   screen_width: 820, screen_height: 1180)
        let markerBounds = MarkerBounds(x: 8, y: 90, width: 256, height: 4)
        precondition(marker(image, markerBounds, viewport: Viewport(width: 820, height: 1180)) == "fedcba9876543210")
        precondition(marker(image, markerBounds, viewport: viewport, iosGeometry: geometry) == "fedcba9876543210")
        precondition(marker(image, MarkerBounds(x: -1, y: 90, width: 256, height: 4), viewport: viewport, iosGeometry: geometry) == nil)
        precondition(marker(image, MarkerBounds(x: 500, y: 90, width: 256, height: 4), viewport: viewport, iosGeometry: geometry) == nil)
        precondition(marker(image, markerBounds, viewport: viewport,
                            iosGeometry: IOSGeometry(screen_frame: MarkerBounds(x: -1, y: 32, width: 702, height: 1013.5), screen_width: 820, screen_height: 1180)) == nil)
        precondition(marker(image, markerBounds, viewport: viewport,
                            iosGeometry: IOSGeometry(screen_frame: MarkerBounds(x: 59, y: 32, width: 702, height: 1013.5), screen_width: 820, screen_height: 1179)) == nil)
    }
    print("Marker pixel decoding checks passed")
} else {
    let args = CommandLine.arguments
    guard args.count == 4 else { fatalError("Usage: extract_frames VIDEO PAGE_LIST OUTPUT_DIRECTORY") }
    let asset = AVURLAsset(url: URL(fileURLWithPath: args[1]))
    let generator = AVAssetImageGenerator(asset: asset)
    generator.appliesPreferredTrackTransform = true
    generator.requestedTimeToleranceBefore = CMTime(seconds: 0.08, preferredTimescale: 600)
    generator.requestedTimeToleranceAfter = CMTime(seconds: 0.08, preferredTimescale: 600)
    let pages = try JSONDecoder().decode([Page].self, from: Data(contentsOf: URL(fileURLWithPath: args[2])))
    let output = URL(fileURLWithPath: args[3], isDirectory: true)
    let offsets = [0.0] + (1...15).flatMap { [-Double($0) / 10, Double($0) / 10] }
    for page in pages {
        var found = false
        for offset in offsets where page.mark + offset >= 0 {
            var actual = CMTime.zero
            guard let frame = try? generator.copyCGImage(at: CMTime(seconds: page.mark + offset, preferredTimescale: 600), actualTime: &actual) else { continue }
            let decoded = marker(frame, page.state.capture_marker_bounds, viewport: page.state.viewport, iosGeometry: page.state.ios_geometry)
            guard decoded == page.state.capture_marker else { continue }
            let destination = CGImageDestinationCreateWithURL(output.appendingPathComponent(page.name) as CFURL, "public.png" as CFString, 1, nil)!
            CGImageDestinationAddImage(destination, frame, nil)
            guard CGImageDestinationFinalize(destination) else { fatalError("Cannot save native frame: \(page.name)") }
            let result: [String: Any] = ["name": page.name, "capture_marker": decoded!, "actual_time": actual.seconds, "requested_time": page.mark, "identity": "pixel_marker_verified", "visual_review": "pending"]
            let data = try JSONSerialization.data(withJSONObject: result, options: [.sortedKeys])
            print(String(data: data, encoding: .utf8)!)
            found = true
            break
        }
        guard found else { fatalError("No video frame carries the exact request marker for \(page.name)") }
    }
}
