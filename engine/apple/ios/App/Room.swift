// The screen: the engine's picture, fingers, the keyboard, and what the engine asks a phone for.
import AVFoundation
import QuickLook
import SafariServices
import UIKit

/// What the engine paints on. Its fingers go to the engine.
final class Canvas: UIView {
  override class var layerClass: AnyClass { CAMetalLayer.self }
  weak var room: Room?
  private var first: UITouch?, second: UITouch?
  /// Something on the page is in both fingers.
  private var both = false
  override var isMultipleTouchEnabled: Bool { get { true } set {} }
  override func touchesBegan(_ t: Set<UITouch>, with e: UIEvent?) {
    var t = t; if first == nil, second == nil, let f = t.popFirst() { first = f; room?.down(f.preciseLocation(in: self)) }
    if second == nil, let f = first, let s = t.popFirst() { second = s; two(f, s) }
  }
  private func two(_ f: UITouch, _ s: UITouch) { both = room?.pinch(f.preciseLocation(in: self), s.preciseLocation(in: self)) ?? false }
  override func touchesMoved(_ t: Set<UITouch>, with e: UIEvent?) {
    guard let f = first else { return }
    if let s = second { if t.contains(f) || t.contains(s) { two(f, s) } } else if t.contains(f) { room?.moved(f.preciseLocation(in: self)) }
  }
  /// One finger is gone: what was in both is let go, and the finger that stays has nothing.
  private func gone(_ t: Set<UITouch>) -> Bool {
    let f = first.map(t.contains) ?? false, s = second.map(t.contains) ?? false; let over = f || (s && both)
    if over { first = nil }; if over || s { second = nil; both = false }; return over
  }
  override func touchesEnded(_ t: Set<UITouch>, with e: UIEvent?) { if gone(t) { room?.up() } }
  override func touchesCancelled(_ t: Set<UITouch>, with e: UIEvent?) { if gone(t) { room?.cancel() } }
  // for whoever listens (Voice.swift)
  lazy var voice = Voice(self)
  override var isAccessibilityElement: Bool { get { false } set {} }
  override var accessibilityElements: [Any]? { get { voice.now() } set {} }
}

final class Room: UIViewController {
  private(set) var engine: Engine?
  let canvas = Canvas()
  private(set) lazy var typing = Typing(in: canvas)
  private lazy var photos = Photos(self)
  private let sound = Sound()
  private var link: CADisplayLink?, nap: Timer?, touching = false, asleep = false, still = 0.0
  /// Addresses pressed before there was an engine to open them.
  private var waiting: [String] = [], phone: String?
  private let light = UIImpactFeedbackGenerator(style: .light)
  private var human: Human?
  private let trace = Trace()
  /// The five keys in the system's own glass, where somebody wants them so (Glass.swift).
  private var glass: UIView?

  override func viewDidLoad() {
    super.viewDidLoad(); view.backgroundColor = UIColor(named: "Paper"); canvas.backgroundColor = UIColor(named: "Paper"); canvas.room = self; view.addSubview(canvas); canvas.frame = view.bounds
    (canvas.layer as! CAMetalLayer).contentsGravity = .topLeft
    typing.typed = { [weak self] t, done in guard let self, let e = self.engine else { return }; warren_typed(e.w, t, done); self.stir() }
    typing.typing = { [weak self] on in guard let self, let e = self.engine else { return }; warren_typing(e.w, on); self.stir(); if !on { self.becomeFirstResponder() } }
    typing.many.photos = { [weak self] in self?.photos.paste() }
    typing.caret = { [weak self] a, b in guard let self, let e = self.engine else { return }; warren_caret(e.w, Float(a), Float(b)); self.stir() }; typing.drag.addTarget(self, action: #selector(dragged(_:)))
    let n = NotificationCenter.default
    n.addObserver(self, selector: #selector(keys(_:)), name: UIResponder.keyboardWillChangeFrameNotification, object: nil)
    n.addObserver(self, selector: #selector(keys(_:)), name: UIResponder.keyboardWillHideNotification, object: nil)
    n.addObserver(self, selector: #selector(short), name: UIApplication.didReceiveMemoryWarningNotification, object: nil)
    n.addObserver(self, selector: #selector(ending), name: UIApplication.willTerminateNotification, object: nil)
    n.addObserver(self, selector: #selector(calm), name: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil)
    registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (r: Room, _: UITraitCollection) in r.manner() }
    let roll = UIPanGestureRecognizer(target: self, action: #selector(rolled(_:))); roll.allowedScrollTypesMask = .all; roll.allowedTouchTypes = []; canvas.addGestureRecognizer(roll)
    canvas.addGestureRecognizer(UIHoverGestureRecognizer(target: self, action: #selector(hovered(_:))))
    probe.isUserInteractionEnabled = false; view.addSubview(probe)
  }
  /// The engine starts as soon as it is known how large the screen is: its first frame is the first thing seen after the launch screen.
  override func viewDidLayoutSubviews() {
    super.viewDidLayoutSubviews(); lay(); if engine == nil, !failed, view.window != nil { start() } else { fit() }
  }
  override func viewSafeAreaInsetsDidChange() { super.viewSafeAreaInsetsDidChange(); lay(); fit() }
  /// Beside a camera or a rounded corner there is only paper: the engine has all of the width it is given.
  private func lay() { let i = view.safeAreaInsets, r = CGRect(x: i.left, y: 0, width: view.bounds.width - i.left - i.right, height: view.bounds.height); if canvas.frame != r { canvas.frame = r } }
  private var px: CGFloat { view.window?.screen.scale ?? traitCollection.displayScale }
  private func start() {
    trace.mark("the screen is there"); failed = true
    let e: Engine; do { e = try Engine(layer: canvas.layer as! CAMetalLayer, size: canvas.bounds.size, px: px) } catch { return sorry(error as? Trouble ?? .paint("\(error)")) }
    failed = false; engine = e; sound.watch(e.song); sound.watch(e.reel); e.trouble = { [weak self] in self?.sorry($0) }; trace.mark("the engine is there"); warren_fingers(e.w, true); warren_lens(e.w, Photos.camera); warren_icons(e.w, UIApplication.shared.supportsAlternateIcons); if #available(iOS 26.0, *) { warren_glass(e.w, true) }; warren_room(e.w, 96 << 20); e.stir = { [weak self] in self?.stir() }; e.unseen = { [weak self] in guard let self, self.resting, let e = self.engine else { return }; if let n = e.idle(CACurrentMediaTime()) { self.serve(n) } }; e.line.settled = { [weak self] in self?.settled() }; e.live.ground = canvas; e.live.changed = { [weak self] in self?.sound.call($0) }; e.show.ground = canvas; e.show.changed = { [weak self] in self?.sound.show($0) }
    e.tidyPhotos(); fit(); manner(); calm(); if let phone { warren_device(e.w, phone) }; for p in waiting { warren_go(e.w, p) }; waiting = []
    link = CADisplayLink(target: self, selector: #selector(tick)); link?.add(to: .main, forMode: .common); step(CACurrentMediaTime()); trace.mark("the first frame"); Bell.one.start()
  }
  private var failed = false
  /// What went wrong, where the app would have been.
  private func sorry(_ t: Trouble) {
    trace.mark("trouble: \(t.words)"); let l = UILabel(); l.text = t.words; l.font = .preferredFont(forTextStyle: .body); l.textColor = .label; l.textAlignment = .center; l.numberOfLines = 0; l.translatesAutoresizingMaskIntoConstraints = false; view.addSubview(l)
    NSLayoutConstraint.activate([l.centerYAnchor.constraint(equalTo: view.centerYAnchor), l.leadingAnchor.constraint(equalTo: view.layoutMarginsGuide.leadingAnchor), l.trailingAnchor.constraint(equalTo: view.layoutMarginsGuide.trailingAnchor)])
  }
  private func fit() {
    guard let e = engine else { return }; let i = view.safeAreaInsets; if e.fit(canvas.bounds.size, px: px, top: i.top, bottom: i.bottom), link != nil { step(CACurrentMediaTime()); stir() }
  }
  private func manner() { guard let e = engine else { return }; warren_manner(e.w, speaks, asked("WARREN_DARK").map { $0 == "1" } ?? (traitCollection.userInterfaceStyle == .dark)); stir() }

  /// Less that moves, when the phone was asked for that.
  @objc private func calm() { guard let e = engine else { return }; warren_still(e.w, UIAccessibility.isReduceMotionEnabled); stir() }

  // ---- time
  @objc private func tick(_ l: CADisplayLink) { step(l.targetTimestamp) }
  private func step(_ now: CFTimeInterval) {
    guard let e = engine, !resting else { return }; keyboard(e); let from = CACurrentMediaTime(); guard let n = e.frame(now) else { return }; serve(n); trace.frame(CACurrentMediaTime() - from)
    // as fast as the screen goes while something is on its way; half of that is plenty for a film or a clock
    let fast = touching || e.moving || probing; if fast != quick { quick = fast; link?.preferredFrameRateRange = fast ? CAFrameRateRange(minimum: 60, maximum: 120, preferred: 120) : CAFrameRateRange(minimum: 20, maximum: 60, preferred: 30) }
    if !fast, e.quiet > 0.4 { sleep() }
  }
  private var quick: Bool?
  /// Nothing moves: no frames until something happens. Looked at now and then, for whatever begins by itself.
  private func sleep() { guard !asleep else { return }; asleep = true; still = 0; link?.isPaused = true; trace.slept(); doze() }
  private func doze() {
    nap?.invalidate(); let t = Timer(timeInterval: still < 3 ? 0.25 : 1, repeats: false) { [weak self] _ in MainActor.assumeIsolated {
      guard let self, self.asleep, !self.resting, let e = self.engine, let n = e.nap(CACurrentMediaTime()) else { return }; self.still += self.still < 3 ? 0.25 : 1; self.serve(n); self.trace.dozed()
      if e.moving || e.quiet < 0.1 { self.stir() } else if self.asleep { self.doze() }
    } }
    t.tolerance = 0.1; nap = t; RunLoop.main.add(t, forMode: .common)
  }
  /// Something happened: frames again.
  func stir() { guard asleep, !resting else { return }; asleep = false; nap?.invalidate(); nap = nil; link?.isPaused = false }

  // ---- in front, behind, asleep
  private var resting = false, task = UIBackgroundTaskIdentifier.invalid
  func front(_ on: Bool) { if let e = engine { warren_front(e.w, on); stir() } }
  /// Nobody sees it any more: what is on its way arrives, everything is written down, and what is not on the screen is let go.
  func rest() {
    guard let e = engine, !resting else { return }; cancel(); sound.stop(); resting = true; link?.isPaused = true; nap?.invalidate(); nap = nil; asleep = false
    if e.live.call != nil || e.show.sings { e.save(); warren_ease(e.w); pocket() } else { part(e) }
  }
  /// Somebody talks on, or listens on, with the phone in their pocket: the line stays open, and what comes over it still gets to where the sound is.
  private func pocket() {
    nap = Timer.scheduledTimer(withTimeInterval: 0.5, repeats: true) { [weak self] t in MainActor.assumeIsolated {
      guard let self, self.resting, let e = self.engine else { return t.invalidate() }; if let n = e.idle(CACurrentMediaTime()) { self.serve(n) }; if e.live.call == nil, !e.show.sings { t.invalidate(); self.part(e) }
    } }
  }
  private func part(_ e: Engine) {
    task = UIApplication.shared.beginBackgroundTask { [weak self] in self?.over() }; e.save(); e.line.rest(); warren_ease(e.w); if e.line.busy == 0 { over() }
  }
  private func settled() { if resting { engine?.save(); over() } }
  private func over() { if task != .invalid { UIApplication.shared.endBackgroundTask(task); task = .invalid } }
  func wake() { guard let e = engine, resting else { return }; over(); nap?.invalidate(); nap = nil; resting = false; e.wake(); e.line.wake(); link?.isPaused = false; quick = nil; step(CACurrentMediaTime()) }
  @objc private func short() { if let e = engine { warren_ease(e.w); warren_live_said(e.w, "{\"t\":\"short\"}"); URLCache.shared.removeAllCachedResponses(); trace.mark("short of memory") } }
  @objc private func ending() { engine?.save(); engine?.live.bye(); if let e = engine { e.show.bye(e.line) } }

  // ---- fingers
  func down(_ p: CGPoint) { guard let e = engine else { return }; touching = true; light.prepare(); warren_down(e.w, Float(p.x), Float(p.y)); from = p; stir() }
  private var from = CGPoint.zero
  /// Where the finger last was: what the system opens beside it points there.
  var pressed: CGRect { CGRect(x: from.x, y: from.y, width: 1, height: 1) }
  func pinch(_ a: CGPoint, _ b: CGPoint) -> Bool { guard let e = engine else { return false }; let took = warren_pinch(e.w, Float(a.x), Float(a.y), Float(b.x), Float(b.y)); stir(); return took }
  func moved(_ p: CGPoint) {
    guard let e = engine else { return }; warren_move(e.w, Float(p.x), Float(p.y))
    // pulled down onto the keyboard, it goes
    if typing.on, height > 120, from.y < canvas.bounds.height - height - 60, p.y > canvas.bounds.height - height + 10 { typing.blur() }
  }
  /// A finger over the words that are being written: the system's field has it, and the page is to move all the same.
  @objc private func dragged(_ g: UIPanGestureRecognizer) {
    let p = g.location(in: canvas), d = g.translation(in: canvas)
    switch g.state { case .began: down(CGPoint(x: p.x - d.x, y: p.y - d.y)); moved(p); case .changed: moved(p); case .ended: up(); default: cancel() }
  }
  func up() { guard let e = engine else { return }; touching = false; warren_up(e.w); stir() }
  func cancel() { guard let e = engine, touching else { return }; touching = false; warren_cancel(e.w); stir() }
  /// A mouse or a trackpad on an iPad.
  @objc private func rolled(_ g: UIPanGestureRecognizer) {
    guard let e = engine else { return }; let p = g.location(in: canvas), d = g.translation(in: canvas); g.setTranslation(.zero, in: canvas); warren_wheel(e.w, Float(p.x), Float(p.y), Float(d.x), Float(d.y), g.state == .ended || g.state == .cancelled ? 2 : 1); stir()
  }
  @objc private func hovered(_ g: UIHoverGestureRecognizer) { guard let e = engine else { return }; let on = g.state == .began || g.state == .changed, p = on ? g.location(in: canvas) : CGPoint(x: -1, y: -1); if on { warren_fingers(e.w, false) } else { warren_fingers(e.w, true) }; _ = warren_points(e.w, Float(p.x), Float(p.y)); stir() }

  // ---- the keyboard
  /// Rides along with the keyboard, unseen: how far it has come is read from here every frame, so the page moves as one with it.
  private let probe = UIView(frame: CGRect(x: 0, y: 0, width: 1, height: 0))
  private var probing = false, height: CGFloat = 0
  @objc private func keys(_ n: Notification) {
    guard let i = n.userInfo, let end = i[UIResponder.keyboardFrameEndUserInfoKey] as? CGRect, let w = view.window else { return }
    let r = view.convert(w.convert(end, from: w.screen.coordinateSpace), from: w); let docked = r.maxY >= view.bounds.height - 1 && n.name != UIResponder.keyboardWillHideNotification
    let h = docked ? max(0, view.bounds.height - r.minY) : 0; let time = i[UIResponder.keyboardAnimationDurationUserInfoKey] as? Double ?? 0.25, curve = i[UIResponder.keyboardAnimationCurveUserInfoKey] as? UInt ?? 7
    probing = true; stir(); UIView.animate(withDuration: time, delay: 0, options: [UIView.AnimationOptions(rawValue: curve << 16), .beginFromCurrentState]) { self.probe.frame.size.height = h } completion: { [weak self] done in if done { self?.probing = false } }
  }
  private func keyboard(_ e: Engine) { let h = probe.layer.animationKeys()?.isEmpty == false ? probe.layer.presentation()?.bounds.height ?? probe.bounds.height : probe.bounds.height; if h != height { height = h; warren_keyboard(e.w, Float(h)) } }
  // a real keyboard
  override var canBecomeFirstResponder: Bool { true }
  override func viewDidAppear(_ a: Bool) { super.viewDidAppear(a); if !typing.on { becomeFirstResponder() } }
  override var keyCommands: [UIKeyCommand]? {
    let go = [(say("หน้าแรก", "Home"), "1", "1"), (say("ปัดดู", "Discover"), "2", "2"), (say("แก๊ง", "Crews"), "3", "3"), (say("แชท", "Chat"), "4", "4"), (say("เพื่อน", "Friends"), "5", "5"), (say("ย้อนกลับ", "Back"), "[", "back"), (say("หาใคร", "Find Someone"), "k", "find"), (say("แชทใหม่", "New Chat"), "n", "new"), (say("โพสต์", "Post"), "\r", "send")].map { UIKeyCommand(title: $0.0, action: #selector(key(_:)), input: $0.1, modifierFlags: .command, propertyList: $0.2) }
    let more = [(UIKeyCommand.inputEscape, "escape")] + (typing.on ? [] : [(UIKeyCommand.inputLeftArrow, "left"), (UIKeyCommand.inputRightArrow, "right"), (UIKeyCommand.inputUpArrow, "up"), (UIKeyCommand.inputDownArrow, "down"), ("\u{8}", "delete")]); let back = typing.on ? [] : [UIKeyCommand(title: say("ย้อน", "Undo"), action: #selector(key(_:)), input: "z", modifierFlags: .command, propertyList: "undo"), UIKeyCommand(title: say("ทำซ้ำ", "Redo"), action: #selector(key(_:)), input: "z", modifierFlags: [.command, .shift], propertyList: "redo")]; return go + back + more.map { let k = UIKeyCommand(title: "", action: #selector(key(_:)), input: $0.0, propertyList: $0.1); k.wantsPriorityOverSystemBehavior = true; return k }
  }
  @objc private func key(_ k: UIKeyCommand) { if let e = engine, let n = k.propertyList as? String { if n == "escape", typing.on, !typing.paging { typing.blur() }; warren_key(e.w, n); stir() } }
  override func pressesBegan(_ p: Set<UIPress>, with e: UIPressesEvent?) { typing.shift = e?.modifierFlags.contains(.shift) == true; super.pressesBegan(p, with: e) }
  override func pressesEnded(_ p: Set<UIPress>, with e: UIPressesEvent?) { typing.shift = false; super.pressesEnded(p, with: e) }

  // ---- what the engine asks for
  private func serve(_ n: News) {
    typing.show(n.field); var keys: Bool?
    for a in n.asks {
      switch a.do {
      case "focus": keys = true
      case "blur": keys = false
      case "tick": light.impactOccurred(intensity: 0.8)
      case "badge": Bell.one.badge(Int(a.n ?? 0))
      case "notify": Bell.one.ask()
      case "lang": chose(a.lang)
      case "pick": if a.from == "song" { photos.song() } else { photos.pick(Int(a.most ?? 10), a.from ?? "any", files: a.files == true) }
      case "paper": paper(a.url ?? "", a.name ?? "", a.keep == true)
      case "open": if let u = URL(string: a.url ?? "", relativeTo: Line.base)?.absoluteURL { outside(u) }
      case "share": share(a.url ?? "", a.text ?? "")
      case "copy": UIPasteboard.general.string = a.text; canvas.voice.tell(say("คัดลอกแล้ว", "Copied"))
      case "route": sound.route(in: canvas)
      case "allow": if let u = URL(string: UIApplication.openSettingsURLString) { UIApplication.shared.open(u) }
      // (the line is open while you talk, so the server leaves it to us)
      case "ring" where resting: Bell.one.tell(a.who ?? "Warren", a.text ?? "", a.path)
      case "ring": canvas.voice.tell("\(a.who ?? ""): \(a.text ?? "")")
      case "human": DispatchQueue.main.asyncAfter(deadline: .now() + 0.05) { [weak self] in self?.check() } /* (once this frame is out: what a page needs to start holds everything else up) */
      case "icon": let n = a.name.flatMap { $0.isEmpty ? nil : "Icon-\($0)" }; if UIApplication.shared.supportsAlternateIcons, UIApplication.shared.alternateIconName != n { UIApplication.shared.setAlternateIconName(n) }
      case "bar": if #available(iOS 26.0, *), let e = engine { if glass == nil, a.bar != nil { let g = Glass(e); canvas.addSubview(g); glass = g }; (glass as? Glass)?.show(a.bar) }
      default: break
      }
    }
    // the last word counts: on the way from one field to the next, the keyboard does not go down and up again
    if let keys { keys ? typing.focus() : typing.blur() }
    if let e = engine { let d = warren_top_dark(e.w); if d != dark { dark = d; setNeedsStatusBarAppearanceUpdate(); view.backgroundColor = d ? .black : .white } } // (on its side a phone shows that paper beside the camera: as light or as dark as what stands next to it)
    canvas.voice.changed()
  }
  private var dark: Bool?
  override var preferredStatusBarStyle: UIStatusBarStyle { dark == true ? .lightContent : .darkContent }
  /// Another place's pages stay in the app, with a way back; what belongs to another app goes there.
  private func outside(_ u: URL) {
    guard u.scheme == "https" || u.scheme == "http" else { UIApplication.shared.open(u); return }
    UIApplication.shared.open(u, options: [.universalLinksOnly: true]) { ok in if !ok { let s = SFSafariViewController(url: u); s.preferredControlTintColor = self.dark == true ? .white : .black; self.present(s, animated: true) } }
  }
  /// A file somebody sent: looked at as the system shows such files, or handed to where the system can put it (Files, Photos, another app).
  private func paper(_ url: String, _ name: String, _ keep: Bool) {
    guard let e = engine else { return }
    Task { [weak self] in
      guard let f = await e.have(url, name) else { warren_paper_is(e.w, 0); e.stir(); return }; warren_paper_is(e.w, 2); guard let self, self.presentedViewController == nil else { return }
      if !keep, QLPreviewController.canPreview(f as NSURL) { let v = QLPreviewController(); self.looked = Looked(f); v.dataSource = self.looked; self.present(v, animated: true); return }
      let v = UIActivityViewController(activityItems: [f], applicationActivities: nil); v.popoverPresentationController?.sourceView = self.canvas; v.popoverPresentationController?.sourceRect = self.pressed; self.present(v, animated: true)
    }
  }
  private var looked: Looked?
  /// The one file that is looked at.
  private final class Looked: NSObject, QLPreviewControllerDataSource {
    let file: URL; init(_ f: URL) { file = f }
    func numberOfPreviewItems(in c: QLPreviewController) -> Int { 1 }
    func previewController(_ c: QLPreviewController, previewItemAt n: Int) -> QLPreviewItem { file as NSURL }
  }
  /// The system's own way to pass something on. A picture of ours goes as a picture, so it can be saved.
  private func share(_ url: String, _ text: String) {
    guard let e = engine else { return }; let key = String(url.split(separator: "#").first ?? "")
    let show = { [weak self] (all: [Any]) in guard let self, !all.isEmpty else { return }; let v = UIActivityViewController(activityItems: all, applicationActivities: nil); v.popoverPresentationController?.sourceView = self.canvas; v.popoverPresentationController?.sourceRect = self.pressed; self.present(v, animated: true) }
    let picture = key.hasPrefix("my-") || key.hasPrefix("era/") || key.hasPrefix("scene/") || key.contains("/media/")
    if !picture { show([URL(string: url, relativeTo: Line.base)?.absoluteURL as Any?, text.isEmpty ? nil : text].compactMap { $0 }); return }
    Task { let d = key.contains("/media/") ? await e.line.get(key.split(separator: "?").first.map(String.init) ?? key) : try? Data(contentsOf: e.url(key)); show([d.flatMap(UIImage.init(data:)) as Any?].compactMap { $0 }) }
  }
  private func check() {
    guard let e = engine, human == nil else { return }
    typing.blur(); let v = UIViewController(); let h = Human { [weak self, weak v] t in v?.presentingViewController?.dismiss(animated: true); self?.human?.view.removeFromSuperview(); self?.human = nil; warren_human(e.w, t); self?.stir() }; human = h
    // most people are let in without being asked anything: it goes on behind the app, and comes forward when there is something to see
    h.view.frame = CGRect(x: 0, y: 0, width: min(400, view.bounds.width), height: 420); view.insertSubview(h.view, at: 0)
    h.seen = { [weak self, unowned h] in self?.ask(h, v) }
  }
  private func ask(_ h: Human, _ v: UIViewController) {
    h.view.removeFromSuperview(); v.view = h.view; v.title = say("ขอเช็กแป๊บนึง", "One quick check"); v.navigationItem.leftBarButtonItem = UIBarButtonItem(systemItem: .cancel, primaryAction: UIAction { _ in h.end("") })
    let n = UINavigationController(rootViewController: v); n.isModalInPresentation = true; n.sheetPresentationController?.detents = [.medium(), .large()]; present(n, animated: true)
  }
  /// A link that was pressed somewhere else.
  /// An address: warren.watsocial.net/@name, or the app's own, warren:///@name, with two slashes as well.
  func go(_ u: URL) { let own = u.scheme == "warren", name = [u.user(percentEncoded: false), u.host(percentEncoded: false)].compactMap { $0 }.joined(separator: "@"), p = own && !name.isEmpty ? "/" + name + u.path : u.path(percentEncoded: false); if own || u.host() == Line.base.host() || u.host() == "warren.watsocial.net" { go(path: p) } }
  func go(path p: String) { if let e = engine { if presentedViewController != nil { dismiss(animated: false) }; warren_go(e.w, p); stir() } else { waiting.append(p) } }
  /// May the phone tell of what comes in (Bell.swift)?
  func bell(_ may: UInt8) { if let e = engine { warren_bell(e.w, may); stir() } }
  func device(_ t: String) { phone = t; if let e = engine { warren_device(e.w, t); stir() } }
}

/// WARREN_TRACE=1: how long things take, for whoever measures: printed, and in trace.txt beside the saved room.
@MainActor final class Trace {
  private let on = asked("WARREN_TRACE") != nil
  private func say(_ t: String) { print(t); fflush(stdout); let u = Engine.home.appendingPathComponent("trace.txt"); if let f = try? FileHandle(forWritingTo: u) { _ = try? f.seekToEnd(); try? f.write(contentsOf: Data((t + "\n").utf8)); try? f.close() } else { try? Data((t + "\n").utf8).write(to: u) } }
  private var times: [Double] = [], naps = 0, said = CACurrentMediaTime()
  private static let born: Double = { var k = kinfo_proc(), n = MemoryLayout<kinfo_proc>.stride, m: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]; sysctl(&m, 4, &k, &n, nil, 0); let t = k.kp_proc.p_starttime; return Double(t.tv_sec) + Double(t.tv_usec) / 1e6 }()
  /// The memory the system counts against the app, in MB.
  static func weight() -> Double { var i = task_vm_info_data_t(), n = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size); _ = withUnsafeMutablePointer(to: &i) { $0.withMemoryRebound(to: integer_t.self, capacity: Int(n)) { task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &n) } }; return Double(i.phys_footprint) / 1_048_576 }
  func mark(_ t: String) { if on { say(String(format: "warren: %@ %.0f ms after it was pressed, %.0f MB", t, (Date().timeIntervalSince1970 - Trace.born) * 1000, Trace.weight())) } }
  func frame(_ t: Double) { guard on else { return }; times.append(t); if CACurrentMediaTime() - said > 1 { tell() } }
  func dozed() { if on { naps += 1; if CACurrentMediaTime() - said > 5 { tell() } } }
  func slept() { if on { tell(); say("warren: asleep") } }
  private func tell() { let s = times.sorted(); if !s.isEmpty || naps > 0 { say(String(format: "warren: %d frames, half under %.1f ms, 95%% under %.1f, worst %.1f; %d naps; %.0f MB", s.count, (s.isEmpty ? 0 : s[s.count / 2]) * 1000, (s.isEmpty ? 0 : s[min(s.count - 1, s.count * 95 / 100)]) * 1000, (s.last ?? 0) * 1000, naps, Trace.weight())) }; times = []; naps = 0; said = CACurrentMediaTime() }
}
