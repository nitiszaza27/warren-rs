// The song of a page, for the Mac and the iPhone: one at a time, in softly and out softly, and the engine is told a few times a
// second how far it is. What the engine shows as playing is what this player says it plays.
// WARREN_MUTE=1: everything happens and nobody hears it, for tests on a machine somebody is sitting at.
import AVFoundation

@MainActor final class Song {
  private let w: Warren, files: URL
  private let loud: Float = asked("WARREN_MUTE") == "1" ? 0 : 0.9
  /// A song is about to begin, or is over: a phone makes room for it among the other sounds, and then gives the room back.
  var changed: (Bool) -> Void = { _ in }
  private(set) var on = false { didSet { if on != oldValue { changed(on) } } }
  private var player: AVPlayer?, key = "", watch: Any?, ended: NSObjectProtocol?, broken: NSKeyValueObservation?, fading: Timer?
  init(_ w: Warren, files: URL) { self.w = w; self.files = files }

  /// `song/x.m4a` came with the app, `my-…` was chosen on this machine; anything else is an address, of the server's when it starts with a slash.
  private func find(_ key: String) -> URL? { key.hasPrefix("my-") ? Engine.home.appendingPathComponent(key) : key.hasPrefix("song/") ? files.appendingPathComponent("songs/\(key.dropFirst(5))") : URL(string: key, relativeTo: Line.base) }
  func take(_ a: Ask) {
    guard a.play == true, let k = a.url, let u = find(k) else { return hush() }
    if k != key || player == nil { drop(); key = k; let p = AVPlayer(url: u); p.volume = 0; p.isMuted = loud == 0; player = p
      // one that cannot be had never begins, so nothing below would hear of it
      broken = p.currentItem?.observe(\.status) { [weak self] i, _ in if i.status == .failed { DispatchQueue.main.async { MainActor.assumeIsolated { if let s = self, s.player?.currentItem === i { s.lost() } } } } }
      watch = p.addPeriodicTimeObserver(forInterval: CMTime(value: 1, timescale: 4), queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.tell() } }
      ended = NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: p.currentItem, queue: .main) { [weak self] _ in MainActor.assumeIsolated { guard let s = self, s.on else { return }; s.on = false; let long = s.long; s.player?.pause(); s.player?.seek(to: .zero); warren_song(s.w, 0, long, false) } }
    }
    guard let p = player else { return }; let at = a.at ?? 0; if abs(p.currentTime().seconds - at) > 0.6 { p.seek(to: CMTime(seconds: at, preferredTimescale: 600), toleranceBefore: .zero, toleranceAfter: .zero) }
    on = true; p.play(); fade(to: loud) {}
  }
  func hush() { guard on else { return }; on = false; let p = player; fade(to: 0) { p?.pause() } }
  /// Something else took the sound: a call, another app, headphones pulled out. The page has to know, nobody pressed anything on it.
  func stop() { guard on, let p = player else { return }; on = false; fading?.invalidate(); fading = nil; p.pause(); warren_song(w, Float(max(0, p.currentTime().seconds)), long, false) }
  private var long: Float { let d = player?.currentItem?.duration.seconds ?? 0; return d.isFinite ? Float(d) : 0 }
  private func tell() {
    guard on, let p = player else { return }
    warren_song(w, Float(max(0, p.currentTime().seconds)), long, p.timeControlStatus == .playing)
  }
  private func lost() { let was = on; on = false; drop(); if was { warren_song(w, -1, 0, false) } }
  private func fade(to v: Float, _ then: @escaping @MainActor () -> Void) {
    fading?.invalidate(); guard let p = player else { return then() }; let from = p.volume; var n: Float = 0
    fading = Timer.scheduledTimer(withTimeInterval: 0.03, repeats: true) { [weak self] t in MainActor.assumeIsolated { n += 1; p.volume = from + (v - from) * min(1, n / 12); if n >= 12 { t.invalidate(); self?.fading = nil; then() } } }
  }
  private func drop() { fading?.invalidate(); fading = nil; if let watch { player?.removeTimeObserver(watch) }; if let ended { NotificationCenter.default.removeObserver(ended) }; player?.pause(); broken = nil; player = nil; watch = nil; ended = nil; key = "" }
}

/// A song somebody chose, as M4A: whatever plays on this machine becomes one, so that it plays on everybody's.
struct Tape: Sendable {
  let data: Data, title: String, by: String
  nonisolated static func make(_ u: URL) async -> Tape? {
    let near = u.startAccessingSecurityScopedResource(); defer { if near { u.stopAccessingSecurityScopedResource() } }
    let a = AVURLAsset(url: u); guard let t = try? await a.loadTracks(withMediaType: .audio), !t.isEmpty, let e = AVAssetExportSession(asset: a, presetName: AVAssetExportPresetAppleM4A) else { return nil }
    let all = (try? await a.load(.commonMetadata)) ?? []; func said(_ k: AVMetadataIdentifier) async -> String { guard let i = AVMetadataItem.metadataItems(from: all, filteredByIdentifier: k).first else { return "" }; return ((try? await i.load(.stringValue)) ?? "") ?? "" }
    let to = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".m4a"); defer { try? FileManager.default.removeItem(at: to) }
    e.metadata = []; e.metadataItemFilter = .forSharing(); do { try await e.export(to: to, as: .m4a) } catch { return nil }
    guard let d = try? Data(contentsOf: to) else { return nil }; let name = await said(.commonIdentifierTitle), by = await said(.commonIdentifierArtist)
    return Tape(data: d, title: String((name.isEmpty ? u.deletingPathExtension().lastPathComponent : name).prefix(110)), by: String(by.prefix(110)))
  }
}
