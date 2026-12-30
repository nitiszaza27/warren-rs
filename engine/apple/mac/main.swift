// Warren on a Mac: a window, a mouse, a keyboard. Everything seen in it is painted by the engine.
import AppKit
import QuartzCore
import UserNotifications
import WebKit
import UniformTypeIdentifiers

/// Typing belongs to the system. This is a real text field without a look, laid where the engine has drawn one.
/// (the vowels and tones on the first line of some letters stand over it: so much is free there)
final class Tall: NSTextFieldCell { static let over: CGFloat = 9; var over: CGFloat = 0; override func drawInterior(withFrame r: NSRect, in v: NSView) { super.drawInterior(withFrame: NSRect(x: r.minX, y: r.minY + over, width: r.width, height: r.height - over), in: v) } }
final class Typing: NSTextField {
  override class var cellClass: AnyClass? { get { Tall.self } set {} }
  override func hitTest(_ p: NSPoint) -> NSView? { currentEditor() == nil ? nil : super.hitTest(p) }
}
/// The same for a password: the system hides it, and keeps other apps from listening in.
final class Secret: NSSecureTextField {
  override func hitTest(_ p: NSPoint) -> NSView? { currentEditor() == nil ? nil : super.hitTest(p) }
}

/// Something is seen through it, and it is not there itself.
final class Hole: NSView {
  override var isFlipped: Bool { true }
  override func hitTest(_ p: NSPoint) -> NSView? { let v = super.hitTest(p); return v === self ? nil : v }
}

final class Room: NSView, NSTextFieldDelegate, NSTextViewDelegate, NSSharingServicePickerDelegate {
  private var its: Engine?, link: CADisplayLink?, field: Field?, look = "", many = false
  /// Whoever asks for it outside a frame has something to tell it: from then on there are frames again (`stir`).
  private var engine: Engine? { if !inside { stir() }; return its }
  private let words = Typing(), secret = Secret()
  /// A page is written in this one, and seen through the hole: as much of it as there is room for.
  private lazy var page = Page(self)
  private let hole = Hole()
  /// And every other field through this one, which is the window, or as much of it as nothing lies over.
  private let sill = Hole()
  private var paging: Bool { window?.firstResponder === page }
  /// The one of the two that is in use.
  private var typing: NSTextField { field?.secret == true ? secret : words }
  /// As much of it as is seen, in the window.
  private var laid: NSRect { typing.frame.offsetBy(dx: sill.frame.minX, dy: sill.frame.minY).intersection(sill.frame) }
  private let metal = CAMetalLayer()
  override var isFlipped: Bool { true }
  /// What is written stays in hand when something beside it is pressed: the engine says when it is let go ("blur"), not the click.
  static var pressing = false
  override var acceptsFirstResponder: Bool { !Room.pressing || !(paging || typing.currentEditor() != nil) }
  override var mouseDownCanMoveWindow: Bool { false }
  override func acceptsFirstMouse(for e: NSEvent?) -> Bool { true }
  override func makeBackingLayer() -> CALayer { metal }

  override func viewDidMoveToWindow() {
    guard let window, its == nil else { return }
    wantsLayer = true; layerContentsRedrawPolicy = .never; sill.clipsToBounds = true; sill.frame = bounds; addSubview(sill)
    for t in [words, secret] as [NSTextField] { t.isBordered = false; t.drawsBackground = false; t.focusRingType = .none; t.delegate = self; t.isHidden = true; sill.addSubview(t) }
    hole.clipsToBounds = true; hole.isHidden = true; hole.addSubview(page); addSubview(hole); page.takes = { [weak self] in self?.pasted() == true }; page.writes = { [weak self] on in if let g = self?.engine { warren_typing(g.w, on) } }
    secret.cell?.isScrollable = true; secret.usesSingleLineMode = true; registerForDraggedTypes([.fileURL, .png, .tiff])
    let sorry = { (t: Trouble) in let w = t.words.components(separatedBy: "\n\n"), a = NSAlert(); a.messageText = w[0]; a.informativeText = w.dropFirst().joined(separator: "\n"); if Drive.on { print("trouble:", t.words); fflush(stdout) } else { a.runModal() } }
    do { its = try Engine(layer: metal, size: bounds.size, px: window.backingScaleFactor) } catch { sorry(error as? Trouble ?? .paint("\(error)")); NSApp.terminate(nil); return }
    if let e = engine { warren_icons(e.w, true) }
    engine?.trouble = sorry; engine?.stir = { [weak self] in self?.wake() }; engine?.unseen = { [weak self] in guard let self, !self.seen, let e = self.its else { return }; self.within { if let n = e.idle(CACurrentMediaTime()) { self.serve(n) } } }; engine?.live.ground = self; engine?.show.ground = self
    fit(); manner(); still(); window.makeFirstResponder(self)
    NSWorkspace.shared.notificationCenter.addObserver(forName: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil, queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.still() } }
    link = displayLink(target: self, selector: #selector(tick)); link?.add(to: .main, forMode: .common)
    // a sleeping display sends no ticks; a test runs anyway
    if Drive.on, CGDisplayIsAsleep(CGMainDisplayID()) != 0 { link?.invalidate(); Timer.scheduledTimer(withTimeInterval: 1.0 / 60, repeats: true) { [weak self] _ in MainActor.assumeIsolated { self?.step(CACurrentMediaTime()) } } }
    // behind other windows the display gives no ticks, but people still write
    Timer.scheduledTimer(withTimeInterval: 0.5, repeats: true) { [weak self] _ in MainActor.assumeIsolated { guard let self, let e = self.its, !(self.asleep && self.seen), CACurrentMediaTime() - self.stepped > 0.4 else { return }; self.within { if let n = e.idle(CACurrentMediaTime()) { self.serve(n) } } } }
    NotificationCenter.default.addObserver(forName: NSWindow.didChangeOcclusionStateNotification, object: window, queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.wake() } }
    for (n, on) in [(NSWindow.didBecomeKeyNotification, true), (NSWindow.didResignKeyNotification, false)] { NotificationCenter.default.addObserver(forName: n, object: window, queue: .main) { [weak self] _ in MainActor.assumeIsolated { if let g = self?.engine, !Drive.on { warren_front(g.w, on); if on { self?.bell() } } } } }
    if let g = engine { warren_keyed(g.w, "⌘K") }; bell(); Drive.start(self)
  }
  override func setFrameSize(_ s: NSSize) { super.setFrameSize(s); fit() }
  override func viewDidChangeBackingProperties() { super.viewDidChangeBackingProperties(); fit() }
  private func fit() { if let e = engine, let window { e.fit(bounds.size, px: window.backingScaleFactor, top: Drive.safe[0], bottom: Drive.safe[1]) } }

  /// Dark or light, as the machine is; WARREN_DARK=1 or 0 for a test.
  private func manner() { guard let e = engine else { return }; warren_manner(e.w, speaks, ProcessInfo.processInfo.environment["WARREN_DARK"].map { $0 == "1" } ?? (effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua)) }
  /// Less that moves, when the machine was asked for that; WARREN_STILL=1 or 0 for a test.
  private func still() { if let e = engine { warren_still(e.w, ProcessInfo.processInfo.environment["WARREN_STILL"].map { $0 == "1" } ?? (!Drive.on && NSWorkspace.shared.accessibilityDisplayShouldReduceMotion)) } }
  override func viewDidChangeEffectiveAppearance() { super.viewDidChangeEffectiveAppearance(); manner() }
  /// The three buttons stand in the middle of the bar, not of the thinner strip macOS keeps for them.
  override func layout() {
    super.layout(); guard let window, !window.styleMask.contains(.fullScreen), let close = window.standardWindowButton(.closeButton), let strip = close.superview?.superview else { return }
    let r = NSRect(x: 0, y: window.frame.height - 44, width: window.frame.width, height: 44); if strip.frame != r { strip.frame = r }
    for (i, b) in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton].enumerated() { if let b = window.standardWindowButton(b) { b.setFrameOrigin(NSPoint(x: 14 + CGFloat(i) * 23, y: (44 - b.frame.height) / 2)) } }
  }

  @objc private func tick(_ l: CADisplayLink) { step(l.targetTimestamp) }
  /// Can anybody see it? Behind other windows it is not painted.
  private var seen: Bool { window?.occlusionState.contains(.visible) == true || Drive.on }
  private func step(_ now: CFTimeInterval) {
    guard let e = its, seen else { return }; var there = false; within { if let n = e.frame(now) { frames += 1; stepped = CACurrentMediaTime(); there = true; serve(n) } }; if !there || Drive.on { return }
    // as fast as the screen goes while something is on its way or somebody is at it; sixty times a second is plenty for a film or a wall, and nothing at all for a window where nothing moves (much as on a phone: ios/App/Room.swift)
    let fast = e.moving || stepped - hands < 0.4; if fast != quick { quick = fast; link?.preferredFrameRateRange = fast ? .default : CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60) }
    if !fast, e.quiet > 0.4, !asleep { asleep = true; naps = 0; link?.isPaused = true; doze() }
  }
  private var asleep = false, inside = false, quick: Bool?, hands: CFTimeInterval = 0, nap: Timer?, naps = 0
  /// What the engine wants in answer to a frame is not something new.
  private func within(_ what: () -> Void) { let was = inside; inside = true; what(); inside = was }
  /// Looked at now and then, for whatever begins by itself.
  private func doze() {
    let t = Timer(timeInterval: naps < 12 ? 0.25 : 1, repeats: false) { [weak self] _ in MainActor.assumeIsolated {
      guard let self, self.asleep, let e = self.its else { return }; self.naps += 1
      if self.seen { self.within { if let n = e.nap(CACurrentMediaTime()) { self.stepped = CACurrentMediaTime(); self.serve(n) } }; if e.moving || e.quiet < 0.1 { return self.wake() } }; if self.asleep { self.doze() }
    } }
    t.tolerance = 0.1; nap = t; RunLoop.main.add(t, forMode: .common)
  }
  /// Frames again: something goes on by itself, or came in.
  private func wake() { guard asleep else { return }; asleep = false; nap?.invalidate(); nap = nil; link?.isPaused = false }
  /// The same for a hand or a key, before the engine hears of it: the time that went by until then is over.
  private func stir() { hands = CACurrentMediaTime(); if asleep { its?.past(hands); wake() } }
  /// the window has the whole screen because of a film, and goes back with it
  var grew = false
  /// A picture as an app stands in the Dock: in the system's shape, with its room around it.
  private func dockIcon(_ i: NSImage) -> NSImage { NSImage(size: NSSize(width: 512, height: 512), flipped: false) { _ in let r = NSRect(x: 50, y: 50, width: 412, height: 412); NSBezierPath(roundedRect: r, xRadius: 93, yRadius: 93).addClip(); i.draw(in: r); return true } }
  private func serve(_ n: News) {
    show(n.field)
    for a in n.asks {
      switch a.do {
      case "ring": ring(a.who ?? "Warren", a.text ?? "")
      case "badge": NSApp.dockTile.badgeLabel = (a.n ?? 0) > 0 ? "\(a.n!)" : nil
      case "open": if let u = URL(string: a.url ?? "", relativeTo: Line.base) { NSWorkspace.shared.open(u) }
      case "focus": focus()
      case "blur": if typing.currentEditor() != nil || paging { window?.makeFirstResponder(self) }
      case "lang": chose(a.lang); (NSApp.delegate as? Shell)?.menus()
      case "pick": pick(Int(a.most ?? 10), a.from ?? "any", a.files == true)
      case "paper": paper(a.url ?? "", a.name ?? "", a.keep == true)
      case "copy": let b = Drive.board; b.clearContents(); b.setString(a.text ?? "", forType: .string)
      case "share": share(a.url ?? "", a.text ?? "")
      case "human": check()
      case "notify": bell(ask: true)
      case "allow" where a.what == "bell": if let u = URL(string: "x-apple.systempreferences:com.apple.Notifications-Settings.extension") { NSWorkspace.shared.open(u) }
      case "allow": if let u = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_\(["cam": "Camera", "screen": "ScreenCapture"][a.what ?? ""] ?? "Microphone")") { NSWorkspace.shared.open(u) }
      case "icon": NSApp.applicationIconImage = a.name.flatMap { $0.isEmpty ? nil : its?.url("era/icon_\($0).jpg") }.flatMap(NSImage.init(contentsOf:)).map(dockIcon)
      case "whole": if !Drive.on, let w = window, w.styleMask.contains(.fullScreen) != (a.on == true), a.on == true || grew { grew = a.on == true; w.toggleFullScreen(nil) }
      case "tick": NSHapticFeedbackManager.defaultPerformer.perform(.alignment, performanceTime: .now)
      default: break
      }
    }
  }
  /// The system's own way to pass a link on, from where it was pressed.
  private func share(_ url: String, _ text: String) {
    guard let u = URL(string: url, relativeTo: Line.base)?.absoluteURL else { return }; let p = window.map { convert($0.mouseLocationOutsideOfEventStream, from: nil) } ?? .zero
    let s = NSSharingServicePicker(items: [u]); s.delegate = self; s.show(relativeTo: NSRect(x: p.x, y: p.y, width: 1, height: 1), of: self, preferredEdge: .minY)
  }
  func sharingServicePicker(_ p: NSSharingServicePicker, sharingServicesForItems all: [Any], proposedSharingServices ways: [NSSharingService]) -> [NSSharingService] { if Drive.on { print("share", all, ways.count, "ways"); fflush(stdout) }; return ways }
  private var human: Human?
  /// Signing up: is it a person? The server's page asks, in a sheet.
  private func check() {
    guard let g = engine, let window, human == nil else { return }
    let s = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 420, height: 420), styleMask: [.titled], backing: .buffered, defer: false)
    let h = Human { [weak self, weak s] t in if let s, s.sheetParent != nil { window.endSheet(s) }; self?.human = nil; warren_human(g.w, t); g.stir() }; human = h
    let v = NSView(frame: s.contentLayoutRect), no = NSButton(title: say("ยกเลิก", "Cancel"), target: self, action: #selector(noHuman)); no.keyEquivalent = "\u{1b}"; no.sizeToFit()
    h.view.frame = NSRect(x: 0, y: 48, width: 420, height: v.bounds.height - 48); h.view.autoresizingMask = [.width, .height]; no.setFrameOrigin(NSPoint(x: 420 - no.frame.width - 12, y: 10)); v.addSubview(h.view); v.addSubview(no); s.contentView = v
    // (most people are let in without being asked anything: it is shown when there is something to see)
    h.seen = { window.beginSheet(s) }
  }
  @objc func noHuman() { human?.end("") }
  /// Somebody wrote while you were not looking.
  private func ring(_ who: String, _ text: String) {
    guard !Drive.on, !NSApp.isActive else { return }; NSApp.requestUserAttention(.informationalRequest)
    let c = UNUserNotificationCenter.current(); c.getNotificationSettings { s in guard s.authorizationStatus == .authorized || s.authorizationStatus == .provisional else { return }; let n = UNMutableNotificationContent(); n.title = who; n.body = text; n.sound = .default; c.add(UNNotificationRequest(identifier: UUID().uuidString, content: n, trigger: nil)) }
  }
  /// May this Mac tell of what comes in? Looked up whenever the window comes to the front; asked for only when somebody pressed for it.
  func bell(ask: Bool = false) {
    guard !Drive.on, Bundle.main.bundleIdentifier != nil else { return }; let c = UNUserNotificationCenter.current()
    let look = { @Sendable in c.getNotificationSettings { s in let how = s.authorizationStatus; Task { @MainActor [weak self] in if let e = self?.its { warren_bell(e.w, how == .notDetermined ? 1 : how == .denied ? 3 : 2); self?.wake() } } } }
    if ask { c.requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in look() } } else { look() }
  }
  private func show(_ f: Field?) {
    if (f?.secret == true) != (field?.secret == true) { let was = typing, on = was.currentEditor() != nil; if on { window?.makeFirstResponder(self) }; was.isHidden = true; was.stringValue = ""; field = f; look = ""; if on { focus() } }
    if let f, f.page {
      if typing.currentEditor() != nil { window?.makeFirstResponder(self) }; typing.isHidden = true; hole.isHidden = false; let y = f.band.count == 2 ? f.band[0] : 0, b = f.band.count == 2 ? f.band[1] : bounds.height
      let r = NSRect(x: 0, y: y, width: bounds.width, height: max(0, b - y)); if hole.frame != r { hole.frame = r }; let o = Page.over, q = NSRect(x: f.x - o.width, y: f.y - y - o.height - f.lift(window?.backingScaleFactor ?? 2), width: f.w + o.width * 2, height: f.h + o.height * 2); if page.frame != q { page.frame = q }
      page.wear(f, window?.backingScaleFactor ?? 2); field = f; return
    }
    if !hole.isHidden { let on = paging; if on { window?.makeFirstResponder(self) }; hole.isHidden = true; look = ""; if on, f != nil { field = f; focus() } }
    let editing = typing.currentEditor() != nil
    if let f {
      wear(f)
      if !f.secret, f.lines != many { many = f.lines; typing.cell?.wraps = many; typing.cell?.isScrollable = !many; typing.usesSingleLineMode = !many; typing.lineBreakMode = many ? .byWordWrapping : .byClipping }
      // one line: in the middle of a box one line high, at the top of a taller one
      let line = f.h < f.size * 2 ? f.h : f.size * 1.45, letters = typing.font ?? .systemFont(ofSize: f.size), stands = f.y + (line + letters.ascender + letters.descender) / 2
      let seen = f.cut.map { NSRect(x: 0, y: $0.top, width: bounds.width, height: min($0.foot, bounds.height) - $0.top) } ?? bounds; if sill.frame != seen { sill.frame = seen }
      let px = window?.backingScaleFactor ?? 2, own = f.lines && f.lead > 0, tall = f.lines ? f.h + 8 : ceil(typing.cell?.cellSize.height ?? 22) + 4, r = NSRect(x: f.x - 2, y: (own ? f.y - f.lift(px) - Tall.over : (stands - typing.firstBaselineOffsetFromTop).rounded()) - seen.minY, width: f.w + 2, height: own ? tall + Tall.over : tall)
      if typing.frame != r { typing.frame = r }
      let composing = (typing.currentEditor() as? NSTextView)?.hasMarkedText() == true
      if typing.stringValue != f.text, !composing { typing.stringValue = f.text }
      // (the window has one editor for all of its fields: what was made free in it for the last one is still free)
      let left = ((typing.currentEditor() as? NSTextView)?.textContainerInset.height ?? 0) > 0
      if own || lined || left, !composing { apart(own ? f.line(px) : 0); lined = own }
    } else if editing { window?.makeFirstResponder(self) }
    typing.isHidden = f == nil; field = f
  }
  /// The field takes the look of whatever it lies on: its letters, their colour, a caret that shows there.
  private func wear(_ f: Field) {
    let key = "\(f.face) \(f.size) \(f.ink) \(f.bold)"; guard key != look, f.ink.count == 3 else { return }
    look = key
    let ink = NSColor(srgbRed: f.ink[0], green: f.ink[1], blue: f.ink[2], alpha: 1), dark = 0.3 * f.ink[0] + 0.59 * f.ink[1] + 0.11 * f.ink[2] > 0.5
    typing.font = Type.font(f.face, f.size, bold: f.bold, thai: f.thai) as NSFont; typing.textColor = ink
    typing.appearance = NSAppearance(named: dark ? .darkAqua : .aqua); caret()
  }
  /// Its lines as far from each other as the engine lays them (0: as those letters have it): some letters stand much higher than a line of a message is.
  private var lined = false
  private func apart(_ lead: CGFloat) {
    let p = NSMutableParagraphStyle(); p.minimumLineHeight = lead; p.maximumLineHeight = lead; p.lineBreakMode = .byWordWrapping; let same = { (s: NSAttributedString) in s.length == 0 || (s.attribute(.paragraphStyle, at: s.length - 1, effectiveRange: nil) as? NSParagraphStyle)?.maximumLineHeight == lead && (s.attribute(.paragraphStyle, at: 0, effectiveRange: nil) as? NSParagraphStyle)?.maximumLineHeight == lead }
    let over = lead > 0 ? Tall.over : 0; (typing.cell as? Tall)?.over = over
    if let v = typing.currentEditor() as? NSTextView, let s = v.textStorage { if v.textContainerInset.height != over { v.textContainerInset = NSSize(width: 0, height: over) }; v.typingAttributes[.paragraphStyle] = p; if !same(s) { s.addAttribute(.paragraphStyle, value: p, range: NSRange(location: 0, length: s.length)) } }
    else if !same(typing.attributedStringValue) { let s = NSMutableAttributedString(attributedString: typing.attributedStringValue); s.addAttribute(.paragraphStyle, value: p, range: NSRange(location: 0, length: s.length)); typing.attributedStringValue = s }
  }
  private func caret() { (typing.currentEditor() as? NSTextView)?.insertionPointColor = typing.textColor ?? .white }
  private func focus() { guard let e = engine, field != nil else { return }; if field?.page == true { window?.makeFirstResponder(page); return }; typing.isHidden = false; window?.makeFirstResponder(typing); caret(); let n = (typing.stringValue as NSString).length; typing.currentEditor()?.selectedRange = field?.id == "word" ? NSRange(location: 0, length: n) : NSRange(location: n, length: 0); warren_typing(e.w, true) }
  func textDidChange(_ n: Notification) { page.same(); if let e = engine { warren_typed(e.w, page.string, false); placed() } }
  func textViewDidChangeSelection(_ n: Notification) { if n.object as? NSTextView === page { placed() } }
  private func placed() { if let e = engine, paging, let c = page.caret { warren_caret(e.w, c.0, c.1) } }
  func textView(_ v: NSTextView, doCommandBy s: Selector) -> Bool {
    guard v === page, let e = engine else { return false }
    if s == #selector(insertTab(_:)) || s == #selector(insertBacktab(_:)) { warren_key(e.w, s == #selector(insertTab(_:)) ? "tab" : "backtab"); return true }
    // (the list or the shelf over it goes first, then the window)
    if s == #selector(cancelOperation(_:)) { warren_key(e.w, "escape"); return true }
    return false
  }
  /// Command and Return: sent.
  override func performKeyEquivalent(with e: NSEvent) -> Bool { if e.modifierFlags.intersection(.deviceIndependentFlagsMask).subtracting([.numericPad, .capsLock]) == .command, e.keyCode == 36 || e.keyCode == 76, let g = engine { warren_key(g.w, "send"); return true }; return super.performKeyEquivalent(with: e) }
  func controlTextDidChange(_ n: Notification) { if let e = engine { warren_typed(e.w, typing.stringValue, false) } }
  func controlTextDidEndEditing(_ n: Notification) { if let e = engine { warren_typing(e.w, false) } }
  func control(_ c: NSControl, textView v: NSTextView, doCommandBy s: Selector) -> Bool {
    guard let e = engine else { return false }
    if s == #selector(insertNewline(_:)), field?.lines == true, NSEvent.modifierFlags.contains(.shift) { v.insertNewlineIgnoringFieldEditor(nil); return true }
    if s == #selector(insertNewline(_:)) { warren_typed(e.w, typing.stringValue, true); return true }
    if warren_names_open(e.w), let k = [#selector(moveUp(_:)): "up", #selector(moveDown(_:)): "down", #selector(cancelOperation(_:)): "escape"][s] { warren_key(e.w, k); return true }
    // (up, with nothing written: what was said last can be changed)
    if s == #selector(moveUp(_:)), v.string.isEmpty, warren_mend_last(e.w) { return true }
    if s == #selector(insertTab(_:)) || s == #selector(insertBacktab(_:)) { warren_key(e.w, s == #selector(insertTab(_:)) ? "tab" : "backtab"); return true }
    if s == #selector(cancelOperation(_:)) { if ["find", "who", "reply", "login", "pass"].contains(field?.id ?? "") { warren_key(e.w, "escape") }; window?.makeFirstResponder(self); return true }
    return false
  }

  private func at(_ e: NSEvent) -> (Float, Float) { let p = convert(e.locationInWindow, from: nil); return (Float(p.x), Float(p.y)) }
  override func mouseDown(with e: NSEvent) {
    let p = at(e); guard let g = engine else { return }
    // the window is held by its top edge, wherever the page has nothing to press there
    if p.1 < 44, !warren_points(g.w, p.0, p.1), !Drive.on { if e.clickCount == 2 { window?.performZoom(nil) } else { window?.performDrag(with: e) }; return }
    warren_down(g.w, p.0, p.1)
  }
  override func updateTrackingAreas() {
    super.updateTrackingAreas(); for a in trackingAreas { removeTrackingArea(a) }
    addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseMoved, .cursorUpdate, .activeInKeyWindow, .inVisibleRect], owner: self))
  }
  override func mouseMoved(with e: NSEvent) { let p = at(e); _ = hover(p.0, p.1) }
  override func cursorUpdate(with e: NSEvent) { let p = at(e); _ = hover(p.0, p.1) }
  func hover(_ x: Float, _ y: Float) -> String {
    let (c, name): (NSCursor, String) = paging && hole.frame.contains(NSPoint(x: CGFloat(x), y: CGFloat(y))) && page.frame.offsetBy(dx: 0, dy: hole.frame.minY).contains(NSPoint(x: CGFloat(x), y: CGFloat(y))) ? (.iBeam, "text") : !typing.isHidden && laid.contains(NSPoint(x: CGFloat(x), y: CGFloat(y))) ? (.iBeam, "text") : engine.map { warren_points($0.w, x, y) } == true ? (.pointingHand, "hand") : (.arrow, "arrow")
    c.set(); return name
  }
  /// Two fingers moving by `dy`, for the driven tests.
  func roll(_ x: Float, _ y: Float, _ dy: Float) { if let g = engine { for _ in 0..<10 { warren_wheel(g.w, x, y, 0, dy / 10, 1) }; warren_wheel(g.w, x, y, 0, 0, 2) } }
  override func rightMouseDown(with e: NSEvent) { let p = at(e); if let g = engine { warren_second(g.w, p.0, p.1) } }
  override func mouseDragged(with e: NSEvent) { let p = at(e); if let g = engine { warren_move(g.w, p.0, p.1) } }
  override func mouseUp(with e: NSEvent) { if let g = engine { warren_up(g.w) } }
  override func scrollWheel(with e: NSEvent) {
    guard let g = engine else { return }; let p = at(e)
    let phase: UInt32 = !e.momentumPhase.isEmpty ? 3 : e.phase.isEmpty ? 0 : (e.phase == .ended || e.phase == .cancelled) ? 2 : 1
    // (a mouse says lines, and of one slow notch only a part of one: it is a line at least)
    let by = { (d: CGFloat) -> Float in Float(e.hasPreciseScrollingDeltas || d == 0 ? d : (d < 0 ? min(d, -1) : max(d, 1)) * 12) }
    warren_wheel(g.w, p.0, p.1, by(e.scrollingDeltaX), by(e.scrollingDeltaY), phase)
  }
  override func magnify(with e: NSEvent) { if let g = engine { _ = warren_closer(g.w, Float(1 + e.magnification)) } }
  @objc func undo(_ s: Any?) { if let g = engine { warren_key(g.w, "undo") } }
  @objc func redo(_ s: Any?) { if let g = engine { warren_key(g.w, "redo") } }
  override func keyDown(with e: NSEvent) {
    guard let g = engine else { return }
    let names: [UInt16: String] = [123: "left", 124: "right", 125: "down", 126: "up", 53: "escape", 51: "delete", 117: "delete"]
    if let k = names[e.keyCode] { warren_key(g.w, k); return }
    // start typing anywhere and you are talking
    if let f = field, f.id != "word", let c = e.characters, !c.isEmpty, c.unicodeScalars.allSatisfy({ $0.value >= 32 && !(0xF700...0xF8FF).contains($0.value) }), e.modifierFlags.isDisjoint(with: [.command, .control]) { focus(); typing.currentEditor()?.keyDown(with: e) }
  }

  /// Pictures that were copied go where one writes, or where one is.
  func pasted() -> Bool { let b = Drive.board, all = Pictures.files(b); if !all.isEmpty { engine?.add(photos: Array(all.prefix(10))); return true }; guard let d = Pictures.loose(b) else { return false }; engine?.add(pictures: [d]); return true }
  @objc func paste(_ s: Any?) { _ = pasted() }
  private(set) lazy var letters: Letters = { let v = Letters(); v.isFieldEditor = true; v.takes = { [weak self] in self?.field?.secret != true && self?.pasted() == true }; return v }()
  func take(song u: URL) { Task { await engine?.add(song: u) } }
  /// A file somebody sent: in Downloads, where it is shown, or open in what opens such files. It came from somebody, and is marked as that: the system asks
  /// before anything in it runs. What is packed is never opened by itself.
  private func paper(_ url: String, _ name: String, _ keep: Bool) {
    guard let g = engine else { return }
    Task {
      guard var f = await g.have(url, name) else { warren_paper_is(g.w, 0); g.stir(); return }
      var v = URLResourceValues(); v.quarantineProperties = [kLSQuarantineTypeKey as String: kLSQuarantineTypeInstantMessageAttachment, kLSQuarantineAgentNameKey as String: "Warren"]; try? f.setResourceValues(v)
      let safe = ["pdf", "txt", "mp3", "m4a", "aac", "wav", "flac", "ogg", "mp4", "mov", "webm", "jpg", "jpeg", "png", "gif", "webp"].contains(f.pathExtension.lowercased())
      if !keep, safe { if Drive.on { print("open", f.lastPathComponent); fflush(stdout) } else { NSWorkspace.shared.open(f) }; warren_paper_is(g.w, 2); return }
      guard let down = Drive.on ? FileManager.default.temporaryDirectory : FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask).first else { warren_paper_is(g.w, 0); return }
      let stem = f.deletingPathExtension().lastPathComponent, end = f.pathExtension.isEmpty ? "" : "." + f.pathExtension; var to = down.appendingPathComponent(stem + end), n = 2; while FileManager.default.fileExists(atPath: to.path) { to = down.appendingPathComponent("\(stem) \(n)\(end)"); n += 1 }
      do { try FileManager.default.moveItem(at: f, to: to); if Drive.on { print("kept", to.lastPathComponent); fflush(stdout) } else { DistributedNotificationCenter.default().post(name: Notification.Name("com.apple.DownloadFileFinished"), object: to.path) }; warren_paper_is(g.w, 1) } catch { warren_paper_is(g.w, 0) }; g.stir()
    }
  }
  private func pick(_ most: Int, _ from: String, _ files: Bool) {
    if Drive.on { print("pick", from); fflush(stdout); return } // (a test says which: "photo <path>", "song! <path>")
    let song = from == "song", p = NSOpenPanel(); p.allowedContentTypes = song ? [.audio] : files ? [.data] : [.image, .movie]; p.allowsMultipleSelection = most > 1
    guard let window else { return }
    p.beginSheetModal(for: window) { [weak self] r in if song { if r == .OK, let u = p.url { self?.take(song: u) }; return }; self?.engine?.add(photos: r == .OK ? Array(p.urls.prefix(most)) : []) }
  }
  override func draggingEntered(_ s: NSDraggingInfo) -> NSDragOperation { guard Pictures.on(s.draggingPasteboard) else { return [] }; drags(true); return .copy }
  override func draggingUpdated(_ s: NSDraggingInfo) -> NSDragOperation { Pictures.on(s.draggingPasteboard) ? .copy : [] }
  override func draggingExited(_ s: NSDraggingInfo?) { drags(false) }
  override func draggingEnded(_ s: NSDraggingInfo) { drags(false) }
  func drags(_ on: Bool) { if let g = engine { warren_drags(g.w, on) } }
  override func performDragOperation(_ s: NSDraggingInfo) -> Bool {
    let all = Pictures.files(s.draggingPasteboard), p = convert(s.draggingLocation, from: nil); if all.isEmpty, let d = Pictures.loose(s.draggingPasteboard), let g = engine { warren_dropped(g.w, Float(p.x), Float(p.y)); g.add(pictures: [d]); return true }
    drop(all, at: p); return !all.isEmpty
  }
  func drop(_ all: [URL], at p: NSPoint? = nil) { if let p, let g = engine, !all.isEmpty { warren_dropped(g.w, Float(p.x), Float(p.y)) }; engine?.add(photos: Array(all.prefix(10))) }
  func save() { engine?.save() }
  func bye() { engine?.live.bye(); if let e = engine { e.show.bye(e.line) } }
  // for whoever listens (Voice.swift)
  private lazy var voice = Voice(self)
  override func isAccessibilityElement() -> Bool { false }
  override func accessibilityChildren() -> [Any]? { voice.now() }
  func said() -> [Said] { its?.said() ?? [] }
  func press(_ x: Float, _ y: Float) { if let g = engine { warren_down(g.w, x, y); warren_up(g.w) } }
  func open(_ path: String) { if let g = engine { warren_go(g.w, path) } }
  func go(_ k: String) { if let g = engine { warren_key(g.w, k) } }
  func keys(_ h: Float) { if let g = engine { warren_keyboard(g.w, h) } }
  func lens() { if let g = engine { warren_lens(g.w, true) } }
  func fingers() { if let g = engine { warren_fingers(g.w, true) } }
  func pinch(_ x: Float, _ y: Float, _ d: Float) { if let g = engine { _ = warren_pinch(g.w, x - d, y, x + d, y) } }

  /// What is on the window, engine and text field together, without asking the system for the screen.
  func shot(_ u: URL) {
    guard let g = engine, let window else { return }
    let k = window.backingScaleFactor, w = Int((bounds.width * k).rounded()), h = Int((bounds.height * k).rounded())
    guard let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue), let p = c.data, warren_pixels(g.w, p.assumingMemoryBound(to: UInt8.self), w * h * 4) else { print("no picture"); return }
    if !typing.isHidden, field?.secret != true, let r = typing.bitmapImageRepForCachingDisplay(in: typing.bounds) {
      typing.cacheDisplay(in: typing.bounds, to: r)
      let all = typing.frame.offsetBy(dx: sill.frame.minX, dy: sill.frame.minY), up = { (r: NSRect) in CGRect(x: r.minX * k, y: CGFloat(h) - r.maxY * k, width: r.width * k, height: r.height * k) }
      if let i = r.cgImage, !laid.isNull { c.saveGState(); c.clip(to: up(laid)); c.draw(i, in: up(all)); c.restoreGState() }
    }
    if !hole.isHidden, let r = hole.bitmapImageRepForCachingDisplay(in: hole.bounds) { hole.cacheDisplay(in: hole.bounds, to: r); if let i = r.cgImage { c.draw(i, in: CGRect(x: 0, y: CGFloat(h) - hole.frame.maxY * k, width: hole.frame.width * k, height: hole.frame.height * k)) } }
    let keep = {
      guard let i = c.makeImage(), let d = CGImageDestinationCreateWithURL(u as CFURL, (u.pathExtension == "png" ? "public.png" : "public.jpeg") as CFString, 1, nil) else { return }
      CGImageDestinationAddImage(d, i, [kCGImageDestinationLossyCompressionQuality: 0.92] as CFDictionary); CGImageDestinationFinalize(d)
    }
    // (what is on together, and people's moving pictures, lie over it, each on a page of its own)
    g.show.seen { i in if let i { c.draw(i, in: CGRect(x: 0, y: 0, width: w, height: h)) }; g.live.seen { i in if let i { c.draw(i, in: CGRect(x: 0, y: 0, width: w, height: h)) }; keep() } }
  }
  /// How often it was asked for a frame, and how many of them were new pictures.
  var frames = 0
  var painted: UInt32 { its.map { warren_shown($0.w) } ?? 0 }
  private var stepped: CFTimeInterval = 0
}

/// For testing the real window: WARREN_DRIVE="wait 2;click 640 400;type hello;return;drag 1 2 3 4;key left;wheel 400 400 -300;hover 20 20" sends real events.
/// "keys 336" is the keyboard of a phone, so high (0: gone); "lens" a camera; "over on" pictures held over the window; "photo <file>" lets them go; "send" Command and Return.
/// "hear <file>" goes on with whatever is written into that file from now on, a line at a time: somebody else can use the app as they go, and says "quit" at the end.
/// WARREN_SIZE="1470x849" opens the window that large. WARREN_SAFE="62x34" keeps a phone's clock and its line at the foot free, as on an iPhone.
@MainActor enum Drive {
  static var on: Bool { ProcessInfo.processInfo.environment["WARREN_DRIVE"] != nil }
  static let safe: [CGFloat] = { let v = ProcessInfo.processInfo.environment["WARREN_SAFE"]?.split(separator: "x").compactMap { Double($0) } ?? []; return v.count == 2 ? v.map { CGFloat($0) } : [0, 0] }()
  /// Where copied things go. A test leaves alone what somebody has copied.
  static let board = on ? NSPasteboard(name: NSPasteboard.Name("warren.test")) : .general
  static func start(_ v: NSView) {
    guard let s = ProcessInfo.processInfo.environment["WARREN_DRIVE"], let w = v.window else { return }
    Task { @MainActor in
      var next = s.split(separator: ";").map(String.init), ear = "", heard = 0
      while true {
        if next.isEmpty {
          if ear.isEmpty { break }
          let l = ((try? String(contentsOfFile: ear, encoding: .utf8)) ?? "").components(separatedBy: "\n").dropLast(); next = Array(l.dropFirst(heard)); heard = max(heard, l.count)
          if next.isEmpty { try? await Task.sleep(for: .milliseconds(100)); continue }
        }
        let step = next.removeFirst().trimmingCharacters(in: .whitespaces); if step.isEmpty { continue }
        let a = step.split(separator: " ", maxSplits: 1).map(String.init), rest = a.count > 1 ? a[1] : "", n = rest.split(separator: " ").compactMap { Double($0) }
        let mouse = { (t: NSEvent.EventType, x: Double, y: Double) in w.sendEvent(NSEvent.mouseEvent(with: t, location: NSPoint(x: x, y: v.bounds.height - y), modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: w.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!) }
        let key = { (c: String, code: UInt16) in w.sendEvent(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: w.windowNumber, context: nil, characters: c, charactersIgnoringModifiers: c, isARepeat: false, keyCode: code)!) }
        switch a[0] {
        case "hear": ear = rest
        case "wait": try? await Task.sleep(for: .seconds(n.first ?? 1))
        case "click": mouse(.leftMouseDown, n[0], n[1]); try? await Task.sleep(for: .milliseconds(60)); mouse(.leftMouseUp, n[0], n[1])
        case "hold": mouse(.leftMouseDown, n[0], n[1]); try? await Task.sleep(for: .milliseconds(620)); mouse(.leftMouseUp, n[0], n[1])
        case "drag": mouse(.leftMouseDown, n[0], n[1]); for i in 1...20 { let f = Double(i) / 20; try? await Task.sleep(for: .milliseconds(16)); mouse(.leftMouseDragged, n[0] + (n[2] - n[0]) * f, n[1] + (n[3] - n[1]) * f) }; mouse(.leftMouseUp, n[2], n[3])
        case "type": if let t = w.firstResponder as? NSTextView { t.insertText(rest, replacementRange: NSRange(location: NSNotFound, length: 0)) } else { print("drive: nothing to type into") }
        case "wheel": (v as? Room)?.roll(Float(n[0]), Float(n[1]), Float(n[2]))
        case "hover": print("hover", rest, (v as? Room)?.hover(Float(n[0]), Float(n[1])) ?? "", "over", v.superview?.hitTest(NSPoint(x: n[0], y: v.bounds.height - n[1])).map { "\(Swift.type(of: $0))" } ?? "nothing"); fflush(stdout)
        // a phone's hand: from here on it is fingers; and two of them, round a point, so far apart at first and so far at the end
        case "fingers": (v as? Room)?.fingers()
        case "pinch": mouse(.leftMouseDown, n[0] - n[2] / 2, n[1]); for i in 0...16 { (v as? Room)?.pinch(Float(n[0]), Float(n[1]), Float(n[2] + (n[3] - n[2]) * Double(i) / 16) / 2); try? await Task.sleep(for: .milliseconds(16)) }; mouse(.leftMouseUp, n[0], n[1])
        case "return": key("\r", 36)
        case "undo", "redo": if !NSApp.sendAction(Selector((a[0] + ":")), to: nil, from: nil), let r = v as? Room { NSApp.sendAction(Selector((a[0] + ":")), to: r, from: nil) } // (nobody looks at a window that is driven, so the menu does not find it)
        case "tab": key("\t", 48)
        case "key": if "12345".contains(rest) || ["find", "new", "back"].contains(rest) { (v as? Room)?.go(rest); break }; key(["escape": "\u{1b}", "left": "\u{f702}", "right": "\u{f703}", "down": "\u{f701}", "up": "\u{f700}", "delete": "\u{7f}"][rest] ?? "", ["left": 123, "right": 124, "down": 125, "up": 126, "escape": 53, "delete": 51][rest] ?? 0)
        case "shot": (v as? Room)?.shot(URL(fileURLWithPath: rest)); print(rest, "frames", (v as? Room)?.frames ?? 0, "painted", (v as? Room)?.painted ?? 0, "focus", type(of: w.firstResponder as Any), w.occlusionState.contains(.visible) ? "seen" : "hidden"); fflush(stdout)
        case "window": print("window", w.windowNumber, [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton].compactMap { w.standardWindowButton($0).map { $0.convert($0.bounds, to: nil) } }.map { "\($0.midX),\(w.frame.height - $0.midY)" }); fflush(stdout)
        case "go": (v as? Room)?.open(rest)
        // what VoiceOver is told, asked for the way it asks; "press <words>" presses what is called that
        case "voice": for x in (v.accessibilityChildren() ?? []).compactMap({ $0 as? Spoken }) { print("voice", x.accessibilityRole()?.rawValue ?? "?", x.accessibilityFrame().integral, x.said.words) }; fflush(stdout)
        case "press": let x = (v.accessibilityChildren() ?? []).compactMap { $0 as? Spoken }.first { $0.said.words.hasPrefix(rest) }; print("press", rest, x?.accessibilityPerformPress() ?? false); fflush(stdout)
        case "board": print("board", board.string(forType: .string) ?? "nothing"); fflush(stdout)
        case "cancel": (v as? Room)?.noHuman()
        case "sheet": print("sheet", w.attachedSheet.map { "\(Int($0.frame.width))x\(Int($0.frame.height))" } ?? "none"); fflush(stdout)
        case "colour": print("colour", (v.layer as? CAMetalLayer)?.colorspace?.name as String? ?? "none: numbers go to the screen as they are"); fflush(stdout)
        // the keyboard of a phone, so high; and pictures held over the window
        case "keys": (v as? Room)?.keys(Float(n.first ?? 0))
        case "lens": (v as? Room)?.lens()
        case "over": (v as? Room)?.drags(rest != "off")
        case "send": (v as? Room)?.go("send")
        case "photo": (v as? Room)?.drop([URL(fileURLWithPath: rest)])
        case "song!": (v as? Room)?.take(song: URL(fileURLWithPath: rest))
        case "drop": let w = rest.split(separator: " ", maxSplits: 2).map(String.init); if w.count == 3, let x = Double(w[0]), let y = Double(w[1]) { (v as? Room)?.drop([URL(fileURLWithPath: w[2])], at: NSPoint(x: x, y: y)) }
        case "quit": NSApp.terminate(nil)
        default: print("drive: \(step)?")
        }
        if !ear.isEmpty { fflush(stdout) }
        try? await Task.sleep(for: .milliseconds(120))
      }
    }
  }
}

/// The window, which knows while a press is being handed out.
final class Frame: NSWindow { override func sendEvent(_ e: NSEvent) { Room.pressing = e.type == .leftMouseDown; super.sendEvent(e); Room.pressing = false } }

final class Shell: NSObject, NSApplicationDelegate, NSWindowDelegate {
  var window: NSWindow!, room: Room!
  func windowWillReturnFieldEditor(_ w: NSWindow, to who: Any?) -> Any? { who is Typing ? room.letters : nil }
  func menus() {
    let menu = NSMenu(), app = NSMenuItem(), edit = NSMenuItem(), go = NSMenuItem(), win = NSMenuItem()
    app.submenu = NSMenu(); app.submenu!.addItem(withTitle: say("ซ่อน Warren", "Hide Warren"), action: #selector(NSApplication.hide(_:)), keyEquivalent: "h"); app.submenu!.addItem(withTitle: say("ออกจาก Warren", "Quit Warren"), action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
    edit.submenu = NSMenu(title: say("แก้ไข", "Edit"))
    // while something is written, what is being typed goes back; else the last thing done to your page
    for (t, s, k) in [(say("ย้อน", "Undo"), Selector(("undo:")), "z"), (say("ทำซ้ำ", "Redo"), Selector(("redo:")), "Z"), (say("ตัด", "Cut"), #selector(NSText.cut(_:)), "x"), (say("คัดลอก", "Copy"), #selector(NSText.copy(_:)), "c"), (say("วาง", "Paste"), #selector(NSText.paste(_:)), "v"), (say("เลือกทั้งหมด", "Select All"), #selector(NSText.selectAll(_:)), "a")] { edit.submenu!.addItem(withTitle: t, action: s, keyEquivalent: k) }
    go.submenu = NSMenu(title: say("ไป", "Go"))
    for (t, k, id) in [(say("หน้าแรก", "Home"), "1", "1"), (say("ปัดดู", "Discover"), "2", "2"), (say("แก๊ง", "Crews"), "3", "3"), (say("แชท", "Chat"), "4", "4"), (say("เพื่อน", "Friends"), "5", "5"), (say("ย้อนกลับ", "Back"), "[", "back"), (say("หาใคร", "Find Someone"), "k", "find"), (say("แชทใหม่", "New Chat"), "n", "new")] { let i = go.submenu!.addItem(withTitle: t, action: #selector(Shell.go(_:)), keyEquivalent: k); i.target = self; i.representedObject = id }
    win.submenu = NSMenu(title: say("หน้าต่าง", "Window")); win.submenu!.addItem(withTitle: say("ปิด", "Close"), action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w"); win.submenu!.addItem(withTitle: say("เต็มจอ", "Full Screen"), action: #selector(NSWindow.toggleFullScreen(_:)), keyEquivalent: "f")
    for i in [app, edit, go, win] { menu.addItem(i) }; NSApp.mainMenu = menu
  }
  func applicationDidFinishLaunching(_ n: Notification) {
    menus()
    // the pages were made for a full screen: as much of it as there is
    let free = NSScreen.main?.visibleFrame.size ?? NSSize(width: 1280, height: 800), asked = ProcessInfo.processInfo.environment["WARREN_SIZE"]?.split(separator: "x").compactMap { Double($0) }
    let size = asked.map { NSSize(width: $0[0], height: $0[1]) } ?? NSSize(width: min(free.width, 1470), height: min(free.height, 920))
    window = Frame(contentRect: NSRect(origin: .zero, size: size), styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
    window.title = "Warren"; window.titlebarAppearsTransparent = true; window.titleVisibility = .hidden; window.backgroundColor = .black
    window.minSize = NSSize(width: 380, height: 560); window.collectionBehavior = .fullScreenPrimary; window.delegate = self; window.isReleasedWhenClosed = false
    room = Room(frame: NSRect(origin: .zero, size: size)); window.contentView = room
    window.center(); if !Drive.on { window.setFrameAutosaveName("page") }
    if Drive.on { window.orderFrontRegardless() } else { window.makeKeyAndOrderFront(nil); NSApp.activate() }
  }
  func windowDidExitFullScreen(_ n: Notification) { room.grew = false; room.go("small") }
  @objc func go(_ i: NSMenuItem) { if let k = i.representedObject as? String { room.go(k) } }
  func applicationShouldTerminateAfterLastWindowClosed(_ a: NSApplication) -> Bool { true }
  func applicationWillTerminate(_ n: Notification) { room.save(); room.bye() }
}

let shell = Shell()
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.delegate = shell
NSApplication.shared.run()
