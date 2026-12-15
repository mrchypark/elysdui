import Foundation
import Vision
import ImageIO
let list = try JSONDecoder().decode([String].self, from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1])))
for path in list {
 let request = VNRecognizeTextRequest()
 request.recognitionLevel = .accurate
 request.recognitionLanguages = ["en-US"]
 request.usesLanguageCorrection = false
 request.regionOfInterest = CGRect(x: 0, y: 0.78, width: 1, height: 0.22)
 do {
  try VNImageRequestHandler(url: URL(fileURLWithPath: path)).perform([request])
  let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
  let record: [String: Any] = ["path": path, "header_text": lines]
  let data = try JSONSerialization.data(withJSONObject: record, options: [.sortedKeys])
  print(String(data: data, encoding: .utf8)!)
 } catch {
  print("{\"path\":\"\(path)\",\"error\":\"OCR failed\"}")
 }
}
