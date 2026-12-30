// What the Mac and the iPhone share: the engine, the films, the photos, the saved house. No layout, no looks.
import AVFoundation
import CoreGraphics
import CoreText
import ImageIO
import QuartzCore
import UniformTypeIdentifiers

struct Ask: Decodable { let `do`: String; let who, what, text, url, method, path, body, kind, key, from, lang, name: String?; let id, n, good, w, h, most: UInt32?; let rev: Int64?; let on, play, keep, files: Bool?; let at: Double?; let bar: Bar?; let cut: [Double]? }
/// The five keys, for the system's glass (core/src/app/keys.rs).
struct Bar: Decodable, Equatable { let at, own: [CGFloat]; let dark: Bool; let keys: [Key]
  struct Key: Decodable, Equatable { let line: Bool; let sign, word: String; let on, down: Bool; let n: Int; let dot: Bool } }
struct Field: Decodable { let id: String; let x, y, w, h: CGFloat; let text: String; let size: CGFloat; let ink: [CGFloat]; let face, thai: String; let lines, secret: Bool; let page, bold, night: Bool; let lead, latin: CGFloat; let band: [CGFloat]
  /// Where it can be seen, when what it lies on goes on under a bar or out of its frame: how far down that begins, and ends.
  var cut: (top: CGFloat, foot: CGFloat)? { band.count == 2 && (page || band[1] > band[0]) ? (band[0], max(band[0], band[1])) : nil }
  /// How far one line is from the next, on whole pixels as the engine lays them.
  func line(_ px: CGFloat) -> CGFloat { (size * (lead > 0 ? lead : 1.42) * px).rounded() / px }
  /// What stands there, as it looks: lines `line` apart, and beside Thai the other letters as large as their face is set. (Moving letters off the foot of
  /// their line takes as much from the distance between the lines, in both systems' text: so they stand on it, and the whole is laid `lift` higher.)
  /// (An emoji is the coloured one, as it will be when it is sent: some letters have a drawing of their own for it.)
  @MainActor func dressed(_ s: NSMutableAttributedString, _ all: [NSAttributedString.Key: Any]) {
    s.setAttributes(all, range: NSRange(location: 0, length: s.length)); defer { var at = 0; for c in s.string { let n = c.utf16.count; if Field.pictured(c) { s.addAttribute(.font, value: CTFontCreateWithName("AppleColorEmoji" as CFString, size, nil), range: NSRange(location: at, length: n)) }; at += n } }; guard latin > 0, latin != 1 else { return }; let small = Type.font(face, size * latin, bold: bold, thai: thai); var from = 0, at = 0, was: Bool?
    func end() { if was == false, at > from { s.addAttribute(.font, value: small, range: NSRange(location: from, length: at - from)) } }
    for c in s.string.unicodeScalars { if !c.properties.isWhitespace { let th = (0xe00...0xe7f).contains(c.value); if th != was { end(); from = at; was = th } }; at += c.utf16.count }; end()
  }
  static func pictured(_ c: Character) -> Bool { let u = c.unicodeScalars; return u.first!.properties.isEmojiPresentation || u.first!.properties.isEmoji && u.contains { $0.value == 0xfe0f } }
  /// Is there anything in it that is not simply in its letters?
  func mixed(_ t: String) -> Bool { latin > 0 && latin != 1 || t.contains(where: Field.pictured) }
  @MainActor func lift(_ px: CGFloat) -> CGFloat { let f = Type.font(face, size, bold: bold, thai: thai); return ((line(px) - CTFontGetAscent(f) - CTFontGetDescent(f)) / 2 * px).rounded() / px }
}
struct News: Decodable { let asks: [Ask]; let field: Field?; let clip: Clip?; let flicks: [Clip]; let live: String?; let show: String?; let films: [Int]; let wants: [Want] }
/// The window in words, for whoever listens to it (core/src/app/spoken.rs).
struct Said: Decodable, Equatable { let id, kind, words: String; let at: [CGFloat]; let on: Bool }
struct Want: Decodable { let id: UInt32, key: String; init(from d: Decoder) throws { var c = try d.unkeyedContainer(); id = try c.decode(UInt32.self); key = try c.decode(String.self) } }

/// Why there is nothing to see, in words: a window that only stays empty tells nobody anything.
enum Trouble: Error, Equatable {
  /// Something that comes with the app is not there.
  case files(String)
  /// This machine's graphics would not do it.
  case paint(String)
  var words: String {
    switch self {
    case .files(let f): say("แอปมาไม่ครบ ลองติดตั้งใหม่อีกครั้ง", "Part of the app is missing. Try installing it again.") + "\n\n" + f
    case .paint(let w): say("เครื่องนี้แสดงภาพไม่ได้", "This device cannot draw the pages.") + "\n\n" + w
    }
  }
}

@MainActor final class Engine {
  let w: Warren
  /// What came with the app. WARREN_FILES: another folder, for a test.
  nonisolated static let files = ProcessInfo.processInfo.environment["WARREN_FILES"].map { URL(fileURLWithPath: $0, isDirectory: true) } ?? Bundle.main.resourceURL!
  private var files: URL { Engine.files }
  private let layer: CAMetalLayer
  private let worlds: [String]
  private var films: [Int: Film] = [:]
  let line = Line()
  /// Something came from outside (an answer, a picture): a shell that stopped asking for frames begins again.
  var stir: () -> Void = {} { didSet { line.stir = { [weak self] in self?.heard() } } }
  /// The same where no frame would come of it, for nobody sees the window: the shell passes on what the engine has to say. (It is looked at twice a second then; a song others have stopped went on for half a second)
  var unseen: () -> Void = {}
  private var hurries = false
  private func heard() { stir(); if show.on, !hurries { hurries = true; DispatchQueue.main.async { [weak self] in self?.hurries = false; self?.unseen() } } }
  /// Did the last frame move something, and for how long has nothing moved or been painted?
  private(set) var moving = false
  var quiet: Double { Double(warren_quiet(w)) }
  private(set) lazy var song = Song(w, files: files)
  private(set) lazy var reel: Reel = { let r = Reel(w, line); r.stir = { [weak self] in self?.stir() }; return r }()
  private(set) lazy var live = Live(w, line)
  private(set) lazy var show = Show { [weak self] in if let self { warren_show_said(self.w, $0); self.heard() } }
  private var told: CFTimeInterval = -9, saving = false, last: CFTimeInterval = 0
  static let home: URL = {
    // WARREN_HOME: another folder, so a test never touches the real room
    let u = ProcessInfo.processInfo.environment["WARREN_HOME"].map { URL(fileURLWithPath: $0, isDirectory: true) } ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent(asked("WARREN_ROOM") ?? "Warren", isDirectory: true)
    try? FileManager.default.createDirectory(at: u, withIntermediateDirectories: true); return u
  }()
  private static var house: URL { home.appendingPathComponent("house.json") }
  private static func edition(_ json: String) -> Int { struct E: Decodable { let edition: Int? }; return (try? JSONDecoder().decode(E.self, from: Data(json.utf8)))?.edition ?? 0 }
  /// The house as it was before its neighbours changed. Kept once and never written over: it may be the only copy of somebody's room.
  private static func keep() { try? FileManager.default.copyItem(at: house, to: home.appendingPathComponent("house.before-eras.json")) }

  init(layer: CAMetalLayer, size: CGSize, px: CGFloat, files: URL = Engine.files) throws {
    guard let sample = try? String(contentsOf: files.appendingPathComponent("house.json"), encoding: .utf8) else { throw Trouble.files("house.json") }
    // without these two not a word can be read
    for f in ["inter-400", "thai-400"] where !FileManager.default.isReadableFile(atPath: files.appendingPathComponent("fonts/\(f).ttf").path) { throw Trouble.files("fonts/\(f).ttf") }
    self.layer = layer; layer.isOpaque = true; layer.contentsScale = px
    let saved = (try? String(contentsOf: Engine.house, encoding: .utf8)) ?? ""
    if Engine.edition(saved) < Engine.edition(sample) { Engine.keep() }
    warren_notes(Engine.home.appendingPathComponent("wrong.txt").path); guard let e = warren_new(Unmanaged.passUnretained(layer).toOpaque(), Float(size.width), Float(size.height), Float(px), saved, sample) else { throw Trouble.paint(take(warren_why())) }
    w = e; worlds = (try? JSONDecoder().decode([String].self, from: Data(take(warren_worlds()).utf8))) ?? []
    for f in (try? FileManager.default.contentsOfDirectory(at: files.appendingPathComponent("fonts"), includingPropertiesForKeys: nil)) ?? [] {
      // the file itself, not a copy: what nobody reads of it never comes into memory. It is given to the engine for good
      if let d = try? NSData(contentsOf: f, options: .alwaysMapped) { _ = Unmanaged.passRetained(d); warren_font(e, f.deletingPathExtension().lastPathComponent, d.bytes.bindMemory(to: UInt8.self, capacity: d.length), d.length) }
    }
    line.w = e; warren_carries(e, Live.there)
  }
  /// How large the window is, how many dots a point has, and how far in the system's own things reach at the top and at the foot.
  /// Nothing happens when it is as it was. True when it changed.
  @discardableResult func fit(_ size: CGSize, px: CGFloat, top: CGFloat = 0, bottom: CGFloat = 0) -> Bool {
    let now = [size.width, size.height, px, top, bottom]; guard size.width > 0, size.height > 0, now != fits else { return false }
    fits = now; layer.contentsScale = px; warren_resize(w, Float(size.width), Float(size.height), Float(px), Float(top), Float(bottom)); return true
  }
  private var fits = [CGFloat]()
  /// Said once, when frame after frame was painted and none reached the window.
  var trouble: (Trouble) -> Void = { _ in }
  private var tries = 0
  /// Pictures that should have come with the app and did not.
  private(set) var missing: [String] = []

  /// One frame: films, picture, then what the engine wants from the system.
  func frame(_ now: CFTimeInterval) -> News? {
    for (i, f) in films { f.next(now) { b in
      CVPixelBufferLockBaseAddress(b, .readOnly); defer { CVPixelBufferUnlockBaseAddress(b, .readOnly) }
      guard let p = CVPixelBufferGetBaseAddress(b) else { return }
      warren_film(w, UInt32(i), UInt32(CVPixelBufferGetWidth(b)), UInt32(CVPixelBufferGetHeight(b)), p.assumingMemoryBound(to: UInt8.self), UInt32(CVPixelBufferGetBytesPerRow(b)))
    } }
    reel.next(now)
    // a display says when its next picture is due, a little ahead of the clock
    let dt = last == 0 ? 1.0 / 60 : max(0, now - last); last = now
    clock(now); moving = warren_frame(w, Float(dt))
    if tries >= 0 { tries = warren_shown(w) > 0 ? -1 : tries + 1; if tries == 300 { tries = -1; trouble(.paint(say("ภาพไปไม่ถึงหน้าจอ", "The picture does not reach the screen") + " (\(Int(layer.drawableSize.width)) x \(Int(layer.drawableSize.height)))")) } }
    return serve(now)
  }
  /// Nothing moved for a while and no frames were asked for: what waited for a moment gets it, and the window is looked at once.
  func nap(_ now: CFTimeInterval) -> News? { let dt = last == 0 ? 0.1 : now - last; last = now; clock(now); warren_idle(w, Float(dt)); reel.next(now); moving = warren_frame(w, 0); return serve(now) }
  /// The time since the last look is over: what happens now is not meant to have happened then.
  func past(_ now: CFTimeInterval) { if last > 0, now > last { warren_idle(w, Float(now - last)); last = now } }
  /// No time went by since the last frame, whatever the clock says: the app was asleep.
  func wake() { last = 0; told = -9 }
  /// WARREN_NOW=<unix milliseconds> stops the clock (in Bangkok): for comparing one machine's picture with another's.
  private static let still = ProcessInfo.processInfo.environment["WARREN_NOW"].flatMap { Int64($0) }
  private var place = ""
  private func clock(_ now: CFTimeInterval) { if now - told > 0.9 { told = now; let here = TimeZone.autoupdatingCurrent.identifier; if Engine.still == nil, here != place { place = here; warren_zone(w, here) }; warren_clock(w, Engine.still ?? Int64(Date().timeIntervalSince1970 * 1000), Engine.still == nil ? Int32(TimeZone.current.secondsFromGMT() / 60) : 420) } }
  /// Nobody can see the window: nothing is painted, but what the server says still arrives.
  func idle(_ now: CFTimeInterval) -> News? { let dt = last == 0 ? 0.1 : now - last; last = now; clock(now); warren_idle(w, Float(dt)); return serve(now) }
  /// What the engine wants from the system, as far as it is the same on a Mac and on a phone.
  private func serve(_ now: CFTimeInterval) -> News? {
    guard let n = try? JSONDecoder().decode(News.self, from: Data(take(warren_news(w)).utf8)) else { return nil }
    let want = Set(n.films)
    for i in want where films[i] == nil && i < worlds.count { films[i] = Film(files.appendingPathComponent("worlds/\(worlds[i]).mp4")) }
    for (i, f) in films { f.run(want.contains(i)) }
    reel.take(n.clip, n.flicks); if let l = n.live { live.take(l) }; if let s = n.show { show.take(s) }
    for a in n.asks where a.do == "hand" { live.hand(a.text ?? "[]") }
    for p in n.wants { fetch(p) }
    for a in n.asks { line.take(a) { self.url($0) } }
    for a in n.asks where a.do == "song" { song.take(a) }
    if n.asks.contains(where: { $0.do == "save" }) { soon() }
    if n.asks.contains(where: { $0.do == "forget" }) { save(false); line.forget(); tidyPhotos(all: true) }
    for a in n.asks where a.do == "card" { if let id = a.id, let rev = a.rev { line.send(card: card(a.n ?? 0, Int(a.w ?? 1200), Int(a.h ?? 630)), to: a.path ?? "/api/me/page/card", rev, Double(a.good ?? 85) / 100, id) } }
    return n
  }
  /// A picture, off the disk or from the server. What came once is kept (the server says how long).
  private func fetch(_ p: Want) {
    let hold = { (x: (w: Int, h: Int, px: [UInt8])?) in if let x { warren_photo(self.w, p.id, UInt32(x.w), UInt32(x.h), x.px); self.stir() } }
    if p.key.hasPrefix("emoji:") { return hold(emoji(String(p.key.dropFirst(6)))) }; if p.key.hasPrefix("emoji+:") { return hold(emoji(String(p.key.dropFirst(7)), 320)) }
    // a film nobody made a still of: its first picture is one
    if let f = Cut.filmed(p.key) { Task { let x = await Cut.first(f); if x == nil { warren_missed(w, p.id) }; hold(x) }; return }
    guard p.key.hasPrefix("/") || p.key.hasPrefix("https://") else { let u = url(p.key), max = p.key.hasPrefix("era/") ? nil : p.key.hasPrefix("scene/") ? 1920 : 1400; Task { let x = await Task.detached { pixels(u, max) }.value; if x == nil, !p.key.hasPrefix("my-") { missing.append(p.key); NSLog("warren: %@ is not there", p.key) }; hold(x) }; return }
    Task { [line] in let d = await line.get(p.key); let x = await Task.detached { d.flatMap { pixels($0) } }.value; if x == nil { warren_missed(w, p.id) }; hold(x) }
  }
  /// On the disk a moment later, whether the window goes on painting or not, and never put off by what comes after: somebody may quit.
  private func soon() { if saving { return }; saving = true; Task { @MainActor [weak self] in try? await Task.sleep(for: .milliseconds(250)); guard let self, saving else { return }; save(false) } }
  /// `now`: the app is about to stop, so it has to be on the disk before this returns.
  func save(_ now: Bool = true) { saving = false; let d = Data(take(warren_house(w)).utf8), u = Engine.house; let put = { @Sendable () -> Void in try? d.write(to: u, options: .atomic) }; if now { Engine.disk.sync(execute: put) } else { Engine.disk.async(execute: put) } }
  private static let disk = DispatchQueue(label: "warren.house", qos: .utility)
  /// Photos made here that nothing shows any more, of those older than a day; `all` of them once somebody has signed out. (On a Mac only then: there is room.)
  func tidyPhotos(all now: Bool = false) {
    let home = Engine.home, house = Engine.house; Engine.disk.async {
      guard let saved = try? String(contentsOf: house, encoding: .utf8), let all = try? FileManager.default.contentsOfDirectory(at: home, includingPropertiesForKeys: [.contentModificationDateKey]) else { return }
      for f in all where f.lastPathComponent.hasPrefix("my-") && !saved.contains(f.deletingPathExtension().lastPathComponent) { if let d = try? f.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate, now || Date().timeIntervalSince(d) > 86_400 { try? FileManager.default.removeItem(at: f) } }
    }
  }
  func said() -> [Said] { (try? JSONDecoder().decode([Said].self, from: Data(take(warren_spoken(w)).utf8))) ?? [] }
  /// The picture for links to your page, or a piece of the page itself, painted once more (docs/api.md §4, "The card").
  private func card(_ n: UInt32, _ w: Int, _ h: Int) -> CGImage? {
    var px = [UInt8](repeating: 0, count: w * h * 4); guard warren_card(self.w, n, &px, px.count) else { return nil }
    return px.withUnsafeMutableBytes { b in CGContext(data: b.baseAddress, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)?.makeImage() }
  }
  func url(_ key: String) -> URL { key.hasPrefix("my-") && key.contains(".") ? Engine.home.appendingPathComponent(key) : key.hasPrefix("scene/") ? files.appendingPathComponent("worlds/\(key.dropFirst(6)).jpg") : key.hasPrefix("era/") ? files.appendingPathComponent(key) : key.hasPrefix("my-") ? Engine.home.appendingPathComponent(key + ".jpg") : files.appendingPathComponent("photos/\(key).jpg") }

  /// Keeps a copy of somebody's photo as it will be sent (Clean.swift), and puts it in their room. The name ends in .jpg whatever it
  /// is: everybody who opens it looks inside.
  func add(photo d: Data) async {
    guard let c = await Task.detached(priority: .userInitiated, operation: { Clean(d) }).value else { warren_no_photo(w); stir(); return }
    let key = "my-" + UUID().uuidString.lowercased(); do { try c.data.write(to: Engine.home.appendingPathComponent(key + ".jpg"), options: .atomic) } catch { warren_no_photo(w); stir(); return }
    if c.type == "image/gif", let s = CGImageSourceCreateWithData(c.data as CFData, nil), let i = CGImageSourceCreateImageAtIndex(s, 0, nil) { warren_add_clip(w, key, Float(i.width) / Float(max(1, i.height)), 0, key, false) } else { warren_add_photo(w, key + shape(c.data)) }
    stir()
  }
  /// A film, made small first (Reel.swift): that takes a moment, and the app says so.
  func add(film u: URL) async {
    let long = Double(warren_film_long(w)); warren_add_clip(w, "", 0, 0, "", false); stir(); guard let c = await Task.detached(priority: .userInitiated, operation: { await Cut.make(u, long: long) }).value else { warren_no_photo(w); stir(); return }
    let key = "my-" + UUID().uuidString.lowercased(); do { try c.still.data.write(to: Engine.home.appendingPathComponent(key + ".jpg"), options: .atomic); try c.film.write(to: Engine.home.appendingPathComponent(key + ".mp4"), options: .atomic) } catch { warren_no_photo(w); stir(); return }
    warren_add_clip(w, key, Float(c.shape), Float(c.seconds), key + ".mp4", c.short); stir()
  }
  /// A song for their page: made into one kind of file that plays everywhere, without the pictures and notes in it (Clean.swift).
  func add(song u: URL) async {
    warren_add_song(w, "coming", "", ""); stir(); guard let c = await Tape.make(u) else { warren_add_song(w, "bad", "", ""); stir(); return }
    guard c.data.count <= Clean.song else { warren_add_song(w, "long", "", ""); stir(); return }
    let key = "my-" + UUID().uuidString.lowercased() + ".m4a"; do { try c.data.write(to: Engine.home.appendingPathComponent(key), options: .atomic) } catch { warren_add_song(w, "bad", "", ""); stir(); return }
    warren_add_song(w, key, c.title, c.by); stir()
  }
  /// Any other file: a copy of it, as it is, until it has been sent.
  func add(file u: URL) async {
    let size = (try? u.resourceValues(forKeys: [.fileSizeKey]))?.fileSize ?? 0; if size > Clean.paper { warren_add_paper(w, "", "", "", 0); stir(); return }
    let end = u.pathExtension.lowercased().filter { $0.isASCII && ($0.isLetter || $0.isNumber) }, key = "my-" + UUID().uuidString.lowercased() + "." + (end.isEmpty ? "bin" : end), to = Engine.home.appendingPathComponent(key)
    guard size > 0, await Task.detached(priority: .userInitiated, operation: { (try? FileManager.default.copyItem(at: u, to: to)) != nil }).value else { warren_no_photo(w); stir(); return }
    warren_add_paper(w, key, u.lastPathComponent, UTType(filenameExtension: u.pathExtension)?.preferredMIMEType ?? "application/octet-stream", UInt64(size)); stir()
  }
  /// A file somebody sent, on the disk under its own name, in a folder of its own. Nil: it did not come.
  func have(_ url: String, _ name: String) async -> URL? {
    let from: URL; if url.hasPrefix("my-") { let to = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString); guard (try? FileManager.default.copyItem(at: self.url(url), to: to)) != nil else { return nil }; from = to } else { guard let f = await line.load(url) else { return nil }; from = f }
    let bare = name.replacingOccurrences(of: "/", with: "-").replacingOccurrences(of: ":", with: "-").trimmingCharacters(in: CharacterSet(charactersIn: ". ")), dir = FileManager.default.temporaryDirectory.appendingPathComponent("have-" + UUID().uuidString), to = dir.appendingPathComponent(bare.isEmpty ? "file" : bare)
    do { try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true); try FileManager.default.moveItem(at: from, to: to) } catch { return nil }; return to
  }
  /// How a picture is shaped, for its place to have the right one before it is painted: "#1.3333".
  private func shape(_ d: Data) -> String { guard let s = CGImageSourceCreateWithData(d as CFData, nil), let p = CGImageSourceCopyPropertiesAtIndex(s, 0, nil) as? [CFString: Any], let x = p[kCGImagePropertyPixelWidth] as? Double, let y = p[kCGImagePropertyPixelHeight] as? Double, x > 0, y > 0 else { return "" }; return String(format: "#%.4f", x / y) }
  /// One after the other, in the order they were given, also when more are given before the last ones are done: `one` makes the next of `n` ready and hands it over, or says that there is none.
  func ready(_ n: Int, _ one: @escaping @MainActor (Int) async -> Void) { warren_photos_coming(w, UInt32(n)); stir(); let before = readying; readying = Task { await before?.value; for i in 0..<n { await one(i) } } }
  private var readying: Task<Void, Never>?
  /// It is not there, or cannot be read.
  func none() { warren_no_photo(w); stir() }
  func add(photos all: [URL]) {
    ready(all.count) { [weak self] i in guard let self else { return }; let u = all[i]
      let t = UTType(filenameExtension: u.pathExtension); if t?.conforms(to: .movie) == true { await add(film: u) } else if t?.conforms(to: .image) != true { await add(file: u) } else if let d = await Task.detached(operation: { try? Data(contentsOf: u, options: .mappedIfSafe) }).value { await add(photo: d) } else { none() } }
  }
  func add(pictures all: [Data]) { ready(all.count) { [weak self] i in await self?.add(photo: all[i]) } }
}

func take(_ p: UnsafeMutablePointer<CChar>?) -> String { guard let p else { return "" }; defer { warren_drop(p) }; return String(cString: p) }
/// An emoji as this machine draws it, large enough for the largest place it stands in: `n` across.
func emoji(_ e: String, _ n: Int = 96) -> (w: Int, h: Int, px: [UInt8])? {
  let line = CTLineCreateWithAttributedString(NSAttributedString(string: e, attributes: [NSAttributedString.Key(kCTFontAttributeName as String): CTFontCreateWithName("AppleColorEmoji" as CFString, CGFloat(n) * 0.79, nil)]))
  var px = [UInt8](repeating: 0, count: n * n * 4)
  let ok = px.withUnsafeMutableBytes { b -> Bool in
    guard let c = CGContext(data: b.baseAddress, width: n, height: n, bitsPerComponent: 8, bytesPerRow: n * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
    let r = CTLineGetImageBounds(line, c), k = min(1, CGFloat(n - 2) / max(r.width, r.height, 1))
    c.translateBy(x: CGFloat(n) / 2, y: CGFloat(n) / 2); c.scaleBy(x: k, y: k); c.textPosition = CGPoint(x: -r.midX, y: -r.midY); CTLineDraw(line, c); return true
  }
  return ok ? (n, n, px) : nil
}
/// Thai for anybody who reads it, whichever place it has in their list; English for the rest.
/// What a test asks for. From the environment; in a build made for trying things out also from a file in the app (apple/ios/build.sh),
/// because what starts an app on a simulator may have no way to give it any. Never in one that is handed out.
nonisolated func asked(_ k: String) -> String? { ProcessInfo.processInfo.environment[k] ?? tried[k] }
#if DEBUG
nonisolated private let tried: [String: String] = Bundle.main.url(forResource: "try", withExtension: "json").flatMap { try? JSONDecoder().decode([String: String].self, from: Data(contentsOf: $0)) } ?? [:]
#else
nonisolated private let tried: [String: String] = [:]
#endif
/// Thai where the phone or the Mac is in Thai, or is set to Thailand and has Thai under its first language. Everywhere else English, as on the web (worker/shell.ts, `readsThai`). WARREN_LANG: another, for a test.
nonisolated let speaks: String = {
  if let l = asked("WARREN_LANG") { return l.hasPrefix("th") ? "th" : "en" }
  let all = Locale.preferredLanguages.map { $0.hasPrefix("th") }
  return all.first == true || (Locale.current.region?.identifier == "TH" && all.contains(true)) ? "th" : "en"
}()
/// What somebody chose in the settings instead: for the few words the shell says itself (menus, what a picker is called).
func chose(_ l: String?) { if let l, l == "th" || l == "en" { UserDefaults.standard.set(l, forKey: "lang") } else { UserDefaults.standard.removeObject(forKey: "lang") } }
func say(_ th: String, _ en: String) -> String { (UserDefaults.standard.string(forKey: "lang") ?? speaks) == "th" ? th : en }
nonisolated func pixels(_ d: Data) -> (w: Int, h: Int, px: [UInt8])? { CGImageSourceCreateWithData(d as CFData, nil).flatMap { paint($0, 1400) } }
/// `max` nil: the picture dot for dot, its numbers untouched. Parts of a page must meet to the pixel.
nonisolated func pixels(_ u: URL, _ max: Int?) -> (w: Int, h: Int, px: [UInt8])? { CGImageSourceCreateWithURL(u as CFURL, nil).flatMap { paint($0, max) } }
nonisolated private func paint(_ s: CGImageSource, _ max: Int?) -> (w: Int, h: Int, px: [UInt8])? {
  let p = CGImageSourceCopyPropertiesAtIndex(s, 0, nil) as? [CFString: Any], w = p?[kCGImagePropertyPixelWidth] as? Double ?? 1, h = p?[kCGImagePropertyPixelHeight] as? Double ?? 1
  guard var i = max.map({ thumb(s, Int(longest(w, h, Double($0)))) }) ?? CGImageSourceCreateImageAtIndex(s, 0, nil) else { return nil }
  if max == nil, i.colorSpace?.model == .rgb, let same = i.copy(colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!) { i = same }
  return painted(i)
}
nonisolated func painted(_ i: CGImage) -> (w: Int, h: Int, px: [UInt8])? {
  var px = [UInt8](repeating: 0, count: i.width * i.height * 4)
  let ok = px.withUnsafeMutableBytes { b -> Bool in
    guard let c = CGContext(data: b.baseAddress, width: i.width, height: i.height, bitsPerComponent: 8, bytesPerRow: i.width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
    c.draw(i, in: CGRect(x: 0, y: 0, width: i.width, height: i.height)); return true
  }
  return ok ? (i.width, i.height, px) : nil
}

/// The font a page types in: the same file the engine draws with, Thai and Japanese borrowed from the engine's own as well.
@MainActor enum Type {
  private static var made: [String: CTFont] = [:]
  private static func file(_ id: String) -> CTFontDescriptor? { (CTFontManagerCreateFontDescriptorsFromURL(Engine.files.appendingPathComponent("fonts/\(id).ttf") as CFURL) as? [CTFontDescriptor])?.first }
  /// `thai`: what its Thai letters are borrowed from, as the engine borrows them.
  static func font(_ face: String, _ size: CGFloat, bold: Bool = false, thai: String = "") -> CTFont {
    let key = "\(face) \(size) \(bold) \(thai)"; if let f = made[key] { return f }
    let fat = bold || face.contains("-700"), more = (face.isEmpty ? [bold ? "thai-700" : "thai-400"] : [thai.isEmpty ? fat ? "sarabun-700" : "sarabun" : thai, "kosugi", "thai-400"]).compactMap(file)
    let d = (face.isEmpty ? file(bold ? "inter-700" : "inter-400") : bold ? file(face.replacingOccurrences(of: "-400", with: "-700")) ?? file(face) : file(face)) ?? CTFontDescriptorCreateWithNameAndSize("Helvetica" as CFString, size)
    let f = CTFontCreateWithFontDescriptor(CTFontDescriptorCreateCopyWithAttributes(d, [kCTFontCascadeListAttribute: more] as CFDictionary), size, nil)
    made[key] = f; return f
  }
}

/// A world's film: silent, forever, and only while somebody is looking at it.
@MainActor final class Film {
  private let player = AVQueuePlayer(), out: AVPlayerItemVideoOutput
  private let loop: AVPlayerLooper
  private var on = false, tapped: AVPlayerItem?
  init(_ u: URL) {
    player.isMuted = true; player.preventsDisplaySleepDuringVideoPlayback = false; player.allowsExternalPlayback = false
    // the films are 709; handed over as they are, like the browser does
    out = AVPlayerItemVideoOutput(pixelBufferAttributes: [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA])
    let item = AVPlayerItem(url: u); loop = AVPlayerLooper(player: player, templateItem: item)
  }
  func run(_ want: Bool) { if want != on { on = want; want ? player.play() : player.pause() } }
  func next(_ now: CFTimeInterval, _ use: (CVPixelBuffer) -> Void) {
    guard on, let item = player.currentItem else { return }
    if item !== tapped { tapped?.remove(out); item.add(out); tapped = item }
    let t = out.itemTime(forHostTime: now)
    if out.hasNewPixelBuffer(forItemTime: t), let b = out.copyPixelBuffer(forItemTime: t, itemTimeForDisplay: nil) { use(b) }
  }
}
