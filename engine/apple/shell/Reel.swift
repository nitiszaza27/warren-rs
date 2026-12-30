// Clips and GIFs, for the Mac and the iPhone. The engine says which one is looked at (core/src/app/clip.rs); it goes around and around here,
// without a sound until somebody asks for it, and its pictures go to where its still hung. Beside it small ones go round that never have a sound.
// And the other way: a film somebody chose, made small and ready to be sent.
import AVFoundation
import CoreGraphics
import ImageIO

struct Clip: Decodable, Equatable { let id: UInt32; let url: String; var loud: Bool; let at: Double?
  func same(_ c: Clip?) -> Bool { id == c?.id && url == c?.url }
}

@MainActor final class Reel {
  private let w: Warren, line: Line
  private var now: Roll?, few: [UInt32: Roll] = [:]
  /// How far each was when it was left: one that comes back into view goes on from there.
  private var left: [String: CMTime] = [:]
  /// One that can be heard is about to play, or no more: a phone makes room for it among the other sounds.
  var changed: (Bool) -> Void = { _ in }
  init(_ w: Warren, _ line: Line) { self.w = w; self.line = line }

  var loud: Bool { now?.clip.loud ?? false }
  /// Something else took the sound.
  func hush() { if loud { warren_clip_hushed(w); now?.quiet() } }
  func take(_ c: Clip?, _ small: [Clip]) {
    if c?.loud ?? false != loud { changed(c?.loud ?? false) }
    if let c, let n = now, c.same(n.clip) { n.loud(c.loud) } else {
      if let n = now { if left.count > 40 { left = [:] }; left[n.clip.url] = n.end(); now = nil }
      if let c { now = Roll(c, from: c.at.map { CMTime(seconds: $0, preferredTimescale: 600) } ?? left[c.url], line) { [weak self] in self?.stir() } }
    }
    for (id, r) in few where !small.contains(where: { $0.same(r.clip) }) { _ = r.end(); few[id] = nil }
    for c in small where few[c.id] == nil { few[c.id] = Roll(c, from: nil, line) { [weak self] in self?.stir() } }
  }
  /// The pictures that are due, where there are new ones.
  func next(_ host: CFTimeInterval) { now?.next(host, w); for r in few.values { r.next(host, w) } }
  /// Something new came although nobody asked for a frame.
  var stir: () -> Void = {}
}

/// One that goes round, into the picture it belongs to.
@MainActor private final class Roll {
  private(set) var clip: Clip
  private var player: AVPlayer?, out: AVPlayerItemVideoOutput?, ended: NSObjectProtocol?, fresh: CVPixelBuffer?, over = false
  private let stir: () -> Void
  private static let mute = asked("WARREN_MUTE") == "1"

  init(_ c: Clip, from: CMTime?, _ line: Line, _ stir: @escaping () -> Void) {
    clip = c; self.stir = stir
    guard c.url.lowercased().split(separator: "?")[0].hasSuffix(".mp4") else { flick(line); return }
    guard let u = c.url.hasPrefix("my-") ? Engine.home.appendingPathComponent(c.url) : URL(string: c.url, relativeTo: Line.base)?.absoluteURL else { return }
    Task { [weak self] in
      let a = AVURLAsset(url: u); guard let t = try? await a.loadTracks(withMediaType: .video).first, let way = try? await t.load(.preferredTransform) else { return }
      let item = AVPlayerItem(asset: a), out = AVPlayerItemVideoOutput(pixelBufferAttributes: [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]); item.preferredForwardBufferDuration = 4
      // one that was filmed on its side says so, and is turned by whoever plays it
      if !way.isIdentity { item.videoComposition = try? await AVMutableVideoComposition.videoComposition(withPropertiesOf: a) }
      guard let s = self, !s.over else { return }; item.add(out); let p = AVPlayer(playerItem: item); p.isMuted = !s.clip.loud || Roll.mute; p.actionAtItemEnd = .none; p.preventsDisplaySleepDuringVideoPlayback = false; p.allowsExternalPlayback = false
      s.ended = NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: item, queue: .main) { [weak p] _ in MainActor.assumeIsolated { p?.seek(to: .zero, toleranceBefore: .zero, toleranceAfter: .zero); p?.play() } }
      if let from { await p.seek(to: from) }; guard !s.over else { return }; (s.player, s.out) = (p, out); p.play()
    }
  }
  func loud(_ on: Bool) { if on != clip.loud { clip.loud = on; player?.isMuted = !on || Roll.mute } }
  func quiet() { player?.isMuted = true }
  /// Stops for good; gives back how far it was.
  func end() -> CMTime? { over = true; let at = player?.currentTime(); player?.pause(); if let ended { NotificationCenter.default.removeObserver(ended) }; (player, out, ended, fresh) = (nil, nil, nil, nil); return at }
  func next(_ host: CFTimeInterval, _ w: Warren) {
    if let o = out { let t = o.itemTime(forHostTime: host); if o.hasNewPixelBuffer(forItemTime: t), let b = o.copyPixelBuffer(forItemTime: t, itemTimeForDisplay: nil) { fresh = b } }
    guard let b = fresh else { return }; fresh = nil; CVPixelBufferLockBaseAddress(b, .readOnly); defer { CVPixelBufferUnlockBaseAddress(b, .readOnly) }
    if let p = CVPixelBufferGetBaseAddress(b) { warren_clip(w, clip.id, UInt32(CVPixelBufferGetWidth(b)), UInt32(CVPixelBufferGetHeight(b)), p.assumingMemoryBound(to: UInt8.self), UInt32(CVPixelBufferGetBytesPerRow(b))) }
  }

  /// A GIF: the system knows how long each of its pictures stays.
  private func flick(_ line: Line) {
    let url = clip.url; Task { [weak self] in
      let d = url.hasPrefix("my-") ? try? Data(contentsOf: Engine.home.appendingPathComponent(url + ".jpg"), options: .mappedIfSafe) : await line.get(url)
      guard let d, let s = CGImageSourceCreateWithData(d as CFData, nil), CGImageSourceGetCount(s) > 1, self?.over == false else { return }
      CGAnimateImageDataWithBlock(d as CFData, [kCGImageAnimationLoopCount: Double.infinity] as CFDictionary) { [weak self] _, i, stop in
        MainActor.assumeIsolated { guard let s = self, !s.over else { stop.pointee = true; return }; s.fresh = Roll.buffer(i); s.stir() }
      }
    }
  }
  private static func buffer(_ i: CGImage) -> CVPixelBuffer? {
    let k = min(1, 960 / Double(max(i.width, i.height))), (w, h) = (max(1, Int(Double(i.width) * k)), max(1, Int(Double(i.height) * k))); var b: CVPixelBuffer?
    CVPixelBufferCreate(nil, w, h, kCVPixelFormatType_32BGRA, nil, &b); guard let b else { return nil }; CVPixelBufferLockBaseAddress(b, []); defer { CVPixelBufferUnlockBaseAddress(b, []) }
    guard let c = CGContext(data: CVPixelBufferGetBaseAddress(b), width: w, height: h, bitsPerComponent: 8, bytesPerRow: CVPixelBufferGetBytesPerRow(b), space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue) else { return nil }
    c.clear(CGRect(x: 0, y: 0, width: w, height: h)); c.draw(i, in: CGRect(x: 0, y: 0, width: w, height: h)); return b
  }
}

/// A film somebody chose, as it can be sent: H.264 that every machine plays, upright, no longer than half a minute and no larger than 30 MB,
/// without where, when and with what it was taken; and its first picture that is not black.
struct Cut: Sendable {
  static let most = 30 << 20
  let film: Data, still: Clean, shape: Double, seconds: Double, short: Bool
  /// `long`: so many seconds of it, from the beginning. One that is longer than a post may have goes to somebody, and there it may be no larger than any other file.
  static func make(_ u: URL, long: Double = 30) async -> Cut? {
    let most = long > 30 ? Clean.paper : Cut.most
    let a = AVURLAsset(url: u); guard let all = try? await a.load(.duration).seconds, all.isFinite, all > 0.1, let t = try? await a.loadTracks(withMediaType: .video).first, let way = try? await t.load(.preferredTransform) else { return nil }
    let seconds = min(all, long); var film: Data?
    for (how, last) in [(AVAssetExportPreset1280x720, false), (AVAssetExportPreset960x540, false), (AVAssetExportPreset640x480, true)] {
      guard let e = AVAssetExportSession(asset: a, presetName: how) else { continue }; let to = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".mp4"); defer { try? FileManager.default.removeItem(at: to) }
      e.timeRange = CMTimeRange(start: .zero, duration: CMTime(seconds: seconds, preferredTimescale: 600)); e.metadata = []; e.metadataItemFilter = .forSharing(); e.shouldOptimizeForNetworkUse = true
      if !way.isIdentity { e.videoComposition = try? await AVMutableVideoComposition.videoComposition(withPropertiesOf: a) }
      if #available(macOS 15, iOS 18, *) { do { try await e.export(to: to, as: .mp4) } catch { continue } } else { e.outputURL = to; e.outputFileType = .mp4; await e.export(); if e.status != .completed { continue } }
      if let d = try? Data(contentsOf: to), let c = Clean.film(d), c.count <= most { film = c; break } else if last { return nil }
    }
    guard let film else { return nil }; let g = AVAssetImageGenerator(asset: a); g.appliesPreferredTrackTransform = true; g.maximumSize = CGSize(width: 1280, height: 1280); g.requestedTimeToleranceBefore = .zero; var pick: CGImage?
    for at in [0, 0.4, 1, 2, 4] where at < seconds { guard let i = try? await g.image(at: CMTime(seconds: at, preferredTimescale: 600)).image else { continue }; pick = pick ?? i; if light(i) { pick = i; break } }
    // its numbers as they are: the film is handed to the painter the same way, and one must not jump into the other
    guard let i = pick, let still = Clean(i.copy(colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!) ?? i) else { return nil }
    return Cut(film: film, still: still, shape: Double(i.width) / Double(max(1, i.height)), seconds: seconds, short: all > long + 0.5)
  }
  /// Where the film is that is asked for as a picture, if it is one.
  @MainActor static func filmed(_ key: String) -> URL? { let k = String(key.split(separator: "#")[0]); guard k.split(separator: "?")[0].lowercased().hasSuffix(".mp4") else { return nil }; return k.hasPrefix("my-") ? Engine.home.appendingPathComponent(k) : URL(string: k, relativeTo: Line.base)?.absoluteURL }
  static func first(_ u: URL) async -> (w: Int, h: Int, px: [UInt8])? {
    let g = AVAssetImageGenerator(asset: AVURLAsset(url: u)); g.appliesPreferredTrackTransform = true; g.maximumSize = CGSize(width: 1280, height: 1280)
    guard let i = try? await g.image(at: CMTime(seconds: 0.1, preferredTimescale: 600)).image else { return nil }; return painted(i)
  }
  /// Is there anything to be seen on it?
  private static func light(_ i: CGImage) -> Bool {
    var p = [UInt8](repeating: 0, count: 256); let ok = p.withUnsafeMutableBytes { b in guard let c = CGContext(data: b.baseAddress, width: 16, height: 16, bitsPerComponent: 8, bytesPerRow: 16, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue) else { return false }; c.draw(i, in: CGRect(x: 0, y: 0, width: 16, height: 16)); return true }
    return !ok || p.reduce(0) { $0 + Int($1) } / 256 > 14
  }
}
