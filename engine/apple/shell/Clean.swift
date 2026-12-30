// Where, when and with what a photo was taken is nobody else's business, and anybody who has its address can read the file. So nothing
// of it leaves this machine: Line sends a `Clean` and nothing else, and only this file can make one.
//   Photos      drawn again from their pixels, upright, no larger than the website makes them; JPEG, or PNG where something is see-through.
//   Moving GIF  its frames as they are, without comments and without whatever else programs put between them.
//   Moving WebP its frames as they are, without EXIF and XMP. (A moving PNG becomes a still one.)
//   A film      as Cut (Reel.swift) wrote it anew, with every note in it emptied: what programs and phones write beside the pictures.
//   A song      written anew as M4A without the notes, pictures and names in it (Tape in Song.swift).
//   A file      that somebody chose as one, to send it in a talk: a PDF, a song, something packed. It goes as it is, under its own name, because it is the
//               file they mean. The server empties what it knows of it (worker/img/clean.ts). A photo or a film is never sent this way (Engine `add(file:)`).
// Of every file only the parts it takes to draw it are kept, by name. A part nobody has thought of is left out, not let through.
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

struct Clean: Sendable {
  let data: Data, type: String
  /// What a file is called; a picture has no name of its own.
  private var called: String? = nil
  var name: String { if let called { return called }; return type == "video/mp4" ? "clip.mp4" : type == "audio/mp4" ? "song.m4a" : "photo." + (type == "image/jpeg" ? "jpg" : String(type.dropFirst(6))) }
  /// What the server takes of each kind (shared/limits.ts), in bytes; of the others 10 MB.
  private static let most = ["avatar": 5, "icon": 5, "attachment": 25, "story": 30]
  /// The website's own measure (web/src/lib/photo.ts): the longer side (of one far longer than wide: `longest`), and how many dots in all.
  static let long = 2048.0, dots = 3_690_000.0

  /// `kind`: what it is sent as. Nil: not a picture, or one that cannot be read.
  init?(_ d: Data, for kind: String = "attachment") {
    let most = (Clean.most[kind] ?? 10) << 20
    guard let s = CGImageSourceCreateWithData(d as CFData, nil), let t = CGImageSourceGetType(s) as String?, let p = CGImageSourceCopyPropertiesAtIndex(s, 0, nil) as? [CFString: Any], let w = p[kCGImagePropertyPixelWidth] as? Double, let h = p[kCGImagePropertyPixelHeight] as? Double, w > 0, h > 0 else { return nil }
    if CGImageSourceGetCount(s) > 1 {
      if t == UTType.gif.identifier, let x = Clean.gif(d), x.count <= most { (data, type) = (x, "image/gif"); return }
      if t == UTType.webP.identifier, let x = Clean.webp(d), x.count <= most { (data, type) = (x, "image/webp"); return }
    }
    let fits = min(1, longest(w, h, Clean.long) / max(w, h), (Clean.dots / (w * h)).squareRoot())
    // one that was made clean before is not drawn a second time: it would only lose by it
    if fits == 1, d.count <= most { if t == UTType.jpeg.identifier, Clean.jpeg(d) == d { (data, type) = (d, "image/jpeg"); return }; if t == UTType.png.identifier, Clean.png(d) == d { (data, type) = (d, "image/png"); return } }
    var side = max(w, h) * fits
    while side >= 64 { guard let i = thumb(s, Int(side)), let c = Clean(i) else { return nil }; if c.data.count <= most { self = c; return }; side *= 0.75 }
    return nil
  }
  /// Only this piece of a photo (from its left, its top, how wide and how high, each 0 to 1), drawn anew. Of one that moves: a piece of its first picture.
  init?(piece d: Data, _ c: [Double]) {
    guard c.count == 4, let s = CGImageSourceCreateWithData(d as CFData, nil), let i = thumb(s, 4096) else { return nil }
    let w = Double(i.width), h = Double(i.height), r = CGRect(x: (c[0] * w).rounded(), y: (c[1] * h).rounded(), width: max(1, (c[2] * w).rounded()), height: max(1, (c[3] * h).rounded())).intersection(CGRect(x: 0, y: 0, width: w, height: h))
    guard !r.isEmpty, let part = i.cropping(to: r) else { return nil }; let k = min(1, 1024 / max(r.width, r.height)); if k == 1 { self.init(part); return }
    let size = CGSize(width: max(1, (r.width * k).rounded()), height: max(1, (r.height * k).rounded()))
    guard let g = CGContext(data: nil, width: Int(size.width), height: Int(size.height), bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
    g.interpolationQuality = .high; g.draw(part, in: CGRect(origin: .zero, size: size)); guard let small = g.makeImage() else { return nil }; self.init(small)
  }
  /// A clip that was made here, once more without its notes.
  init?(film d: Data) { guard let x = Clean.film(d), x.count <= Cut.most else { return nil }; (data, type) = (x, "video/mp4") }
  /// A song that was made here (Tape in Song.swift), which has no notes in it.
  init?(song d: Data) { guard d.count <= Clean.song else { return nil }; (data, type) = (d, "audio/mp4") }
  static let song = 20 << 20
  static let paper = 25 << 20
  /// A file, as it is. Its name goes into a line of its own on the way: nothing in it may end that line.
  init?(file d: Data, _ named: String) {
    guard !d.isEmpty, d.count <= Clean.paper else { return nil }; let n = String(named.unicodeScalars.filter { $0.value >= 32 && $0 != "\"" && $0 != "\\" }.map(Character.init)); (data, type, called) = (d, "application/octet-stream", n.isEmpty ? "file" : n)
  }
  /// Something painted here.
  init?(_ i: CGImage, _ good: Double = 0.88) {
    let clear = Clean.clear(i), o = NSMutableData(); guard let d = CGImageDestinationCreateWithData(o, (clear ? UTType.png : .jpeg).identifier as CFString, 1, nil) else { return nil }
    CGImageDestinationAddImage(d, i, [kCGImageDestinationLossyCompressionQuality: good] as CFDictionary); guard CGImageDestinationFinalize(d), let x = clear ? Clean.png(o as Data) : Clean.jpeg(o as Data) else { return nil }
    (data, type) = (x, clear ? "image/png" : "image/jpeg")
  }
  /// Is anything of it see-through? Many files say they could be and are not.
  private static func clear(_ i: CGImage) -> Bool {
    if [.none, .noneSkipFirst, .noneSkipLast].contains(i.alphaInfo) { return false }; var a = [UInt8](repeating: 0, count: i.width * i.height)
    let ok = a.withUnsafeMutableBytes { b in guard let c = CGContext(data: b.baseAddress, width: i.width, height: i.height, bitsPerComponent: 8, bytesPerRow: i.width, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.alphaOnly.rawValue) else { return false }; c.draw(i, in: CGRect(x: 0, y: 0, width: i.width, height: i.height)); return true }
    return ok && a.contains { $0 < 250 }
  }

  /// What goes over the line (POST /api/uploads).
  func form(_ kind: String, _ edge: String) -> Data {
    Data("--\(edge)\r\nContent-Disposition: form-data; name=\"kind\"\r\n\r\n\(kind)\r\n--\(edge)\r\nContent-Disposition: form-data; name=\"file\"; filename=\"\(name)\"\r\nContent-Type: \(type)\r\n\r\n".utf8) + data + Data("\r\n--\(edge)--\r\n".utf8)
  }

  // ---- the files, part by part
  private static func says(_ b: [UInt8], _ i: Int, _ t: String) -> Bool { let u = Array(t.utf8); return i >= 0 && i + u.count <= b.count && Array(b[i..<i + u.count]) == u }
  /// Tables, picture and colours, up to the end of the picture: phones put films and second pictures behind it.
  static func jpeg(_ d: Data) -> Data? {
    let b = [UInt8](d); guard b.count > 4, b[0] == 0xFF, b[1] == 0xD8 else { return nil }; var out = Data([0xFF, 0xD8]), i = 2
    while i + 4 <= b.count {
      guard b[i] == 0xFF else { return nil }; let m = b[i + 1]; if m == 0xFF { i += 1; continue }
      let n = Int(b[i + 2]) << 8 | Int(b[i + 3]), end = i + 2 + n; guard n >= 2, end < b.count else { return nil }
      let keep = switch m { case 0xDB, 0xDD, 0xC0...0xC7, 0xC9...0xCB, 0xCD...0xCF, 0xDA: true; case 0xE0: says(b, i + 4, "JFIF\0") && n == 16; case 0xE2: says(b, i + 4, "ICC_PROFILE\0"); case 0xEE: says(b, i + 4, "Adobe"); default: false }
      if keep { out.append(contentsOf: b[i..<end]) }; i = end; if m != 0xDA { continue }
      var j = i; while j + 1 < b.count, b[j] != 0xFF || b[j + 1] == 0 || (0xD0...0xD7).contains(b[j + 1]) { j += 1 }; guard j + 1 < b.count else { return nil }
      out.append(contentsOf: b[i..<j]); i = j; if b[i + 1] == 0xD9 { out.append(contentsOf: [0xFF, 0xD9]); return out }
    }
    return nil
  }
  /// An MP4 with all that is said about it emptied in place, so that nothing in it moves: where it was taken, when, with what. Nil: it is not one.
  static func film(_ d: Data) -> Data? {
    var b = [UInt8](d); guard b.count > 16, says(b, 4, "ftyp") else { return nil }; let n32 = { (i: Int) in b[i..<i + 4].reduce(0) { $0 << 8 | Int($1) } }; var ok = true, there = false
    func walk(_ from: Int, _ to: Int) {
      var i = from; while i + 8 <= to {
        var n = n32(i), head = 8; let name = String(decoding: b[i + 4..<i + 8], as: UTF8.self); if n == 1 { guard i + 16 <= to else { ok = false; return }; n = n32(i + 8) << 32 | n32(i + 12); head = 16 } else if n == 0 { n = to - i }
        guard n >= head, n <= to - i else { ok = false; return }; let end = i + n
        switch name {
        case "moov": there = true; walk(i + head, end)
        case "trak", "mdia", "minf": walk(i + head, end)
        case "udta", "meta", "uuid", "free", "skip": b.replaceSubrange(i + 4..<i + 8, with: Array("free".utf8)); for k in i + head..<end { b[k] = 0 }
        // when it was made
        case "mvhd", "tkhd", "mdhd": let wide = b[i + head] == 1 ? 16 : 8; guard n >= head + 4 + wide else { ok = false; return }; for k in i + head + 4..<i + head + 4 + wide { b[k] = 0 }
        default: break
        }
        i = end
      }
      if i != to { ok = false }
    }
    walk(0, b.count); return ok && there ? Data(b) : nil
  }
  static func png(_ d: Data) -> Data? {
    let b = [UInt8](d); guard b.count > 8, b[0] == 0x89, says(b, 1, "PNG\r\n\u{1a}\n") else { return nil }; var out = Data(b[0..<8]), i = 8
    while i + 12 <= b.count {
      let n = b[i..<i + 4].reduce(0) { $0 << 8 | Int($1) }, end = i + 12 + n; guard end <= b.count else { return nil }; let name = String(decoding: b[i + 4..<i + 8], as: UTF8.self)
      if ["IHDR", "PLTE", "tRNS", "gAMA", "cHRM", "sRGB", "iCCP", "sBIT", "IDAT", "IEND"].contains(name) { out.append(contentsOf: b[i..<end]) }; if name == "IEND" { return out }; i = end
    }
    return nil
  }
  static func gif(_ d: Data) -> Data? {
    let b = [UInt8](d); guard b.count > 13, says(b, 0, "GIF87a") || says(b, 0, "GIF89a") else { return nil }
    let table = { (f: UInt8) in f & 0x80 != 0 ? 3 << (Int(f & 7) + 1) : 0 }
    /// Where a row of blocks that begins here ends.
    let past = { (from: Int) -> Int? in var k = from; while k < b.count { let n = Int(b[k]); k += n + 1; if n == 0 { return k } }; return nil }
    var i = 13 + table(b[10]); guard i < b.count else { return nil }; var out = Data(b[0..<i])
    while i < b.count {
      switch b[i] {
      case 0x3B: out.append(0x3B); return out
      case 0x2C: guard i + 10 < b.count, let e = past(i + 11 + table(b[i + 9])) else { return nil }; out.append(contentsOf: b[i..<e]); i = e
      case 0x21: guard i + 2 < b.count, let e = past(i + 2) else { return nil }; if b[i + 1] == 0xF9 || b[i + 1] == 0xFF && b[i + 2] == 11 && (says(b, i + 3, "NETSCAPE2.0") || says(b, i + 3, "ANIMEXTS1.0")) { out.append(contentsOf: b[i..<e]) }; i = e
      default: return nil
      }
    }
    return nil
  }
  static func webp(_ d: Data) -> Data? {
    let b = [UInt8](d); guard b.count > 12, says(b, 0, "RIFF"), says(b, 8, "WEBP") else { return nil }
    func parts(_ from: Int, _ to: Int, _ keep: Set<String>) -> Data? {
      var out = Data(), i = from; while i + 8 <= to {
        let name = String(decoding: b[i..<i + 4], as: UTF8.self), n = Int(b[i + 4]) | Int(b[i + 5]) << 8 | Int(b[i + 6]) << 16 | Int(b[i + 7]) << 24, end = i + 8 + n; guard end <= to else { return nil }
        if keep.contains(name) {
          var x = Data(b[i + 8..<end]); if name == "VP8X", n >= 1 { x[0] &= ~0x0C } /* no EXIF and no XMP follow */; if name == "ANMF" { guard n > 16, let y = parts(i + 24, end, ["ALPH", "VP8 ", "VP8L"]) else { return nil }; x = Data(b[i + 8..<i + 24]) + y }
          out.append(contentsOf: b[i..<i + 4]); out.append(contentsOf: size(x.count)); out.append(x); if x.count % 2 == 1 { out.append(0) }
        }
        i = end + n % 2
      }
      return out
    }
    guard let x = parts(12, b.count, ["VP8X", "ICCP", "ANIM", "ANMF", "ALPH", "VP8 ", "VP8L"]) else { return nil }; return Data("RIFF".utf8) + size(x.count + 4) + Data("WEBP".utf8) + x
  }
  private static func size(_ n: Int) -> Data { Data([0, 8, 16, 24].map { UInt8(n >> $0 & 255) }) }
}
/// How long the longer side may be where `most` is enough for an ordinary photo. A conversation of ten screens in one picture would be a stripe nobody can read: its shorter side keeps 900, as long as a graphics card takes it (engine/windows/src/pics.rs and engine/web/site/photo.js do the same).
nonisolated func longest(_ w: Double, _ h: Double, _ most: Double) -> Double { min(8192, max(most, 900 * max(w, h) / max(1, min(w, h)))) }
/// Upright, and no larger than this on its longer side.
nonisolated func thumb(_ s: CGImageSource, _ max: Int) -> CGImage? {
  CGImageSourceCreateThumbnailAtIndex(s, 0, [kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true, kCGImageSourceThumbnailMaxPixelSize: max] as CFDictionary)
}
