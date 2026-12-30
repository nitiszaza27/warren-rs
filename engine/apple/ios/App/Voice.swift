// The picture has no words a screen reader could find. This lays unseen elements over it, made from what the engine knows: what can be
// pressed, every message, whatever is written (core/src/app/spoken.rs).
import UIKit

/// One thing on the screen. The same one stays for as long as it is there, so whoever is listening to it is not thrown elsewhere.
final class Spoken: UIAccessibilityElement {
  weak var voice: Voice?; var said: Said
  init(_ s: Said, _ v: Voice, in c: UIView) { said = s; voice = v; super.init(accessibilityContainer: c); wear(s) }
  func wear(_ s: Said) {
    said = s; accessibilityFrameInContainerSpace = CGRect(x: s.at[0], y: s.at[1], width: s.at[2], height: s.at[3]); accessibilityIdentifier = s.id; accessibilityLabel = s.words
    accessibilityTraits = switch s.kind { case "button": s.on ? [.button, .selected] : .button; case "tab": s.on ? [.button, .selected] : .button; case "message", "words": .staticText; default: .none }
    if s.kind == "field" { accessibilityHint = say("แตะสองครั้งเพื่อพิมพ์", "Double tap to type") }
  }
  override func accessibilityActivate() -> Bool { voice?.press(said) ?? false }
}

@MainActor final class Voice {
  private weak var canvas: Canvas?
  private var all: [Spoken] = [], list: [Any] = [], made = 0.0, dirty = true, heard: [Said] = []
  init(_ c: Canvas) { canvas = c }
  /// Something may have moved: the next time somebody asks, it is looked at again.
  func changed() { dirty = true; guard UIAccessibility.isVoiceOverRunning, CACurrentMediaTime() - made > 0.6 else { return }; let was = heard; _ = now(); if was.map(\.id) != heard.map(\.id) { UIAccessibility.post(notification: .layoutChanged, argument: nil) } }
  func now() -> [Any] {
    guard let canvas, let room = canvas.room, let e = room.engine else { return [] }; let t = CACurrentMediaTime(); guard dirty, t - made > 0.2 else { return list }; made = t; dirty = false
    var old = Dictionary(all.map { ($0.said.id, $0) }, uniquingKeysWith: { a, _ in a }); heard = e.said(); all = heard.map { s in if let o = old.removeValue(forKey: s.id) { if o.said != s { o.wear(s) }; return o }; return Spoken(s, self, in: canvas) }
    list = all.map { x in x.said.kind == "field" ? room.typing.heard(x.said) ?? x : x }; return list
  }
  func press(_ s: Said) -> Bool { guard let r = canvas?.room, s.kind != "words" else { return false }; let p = CGPoint(x: s.at[0] + s.at[2] / 2, y: s.at[1] + s.at[3] / 2); r.down(p); r.up(); return true }
  func tell(_ t: String) { if UIAccessibility.isVoiceOverRunning { UIAccessibility.post(notification: .announcement, argument: t) } }
}
extension Canvas {
  /// Three fingers up or down, and the scrub that means back.
  override func accessibilityScroll(_ d: UIAccessibilityScrollDirection) -> Bool {
    guard let room, let e = room.engine else { return false }; let by: Float = d == .up ? 1 : d == .down ? -1 : 0; guard by != 0 else { return false }
    warren_wheel(e.w, Float(bounds.midX), Float(bounds.midY), 0, by * Float(bounds.height) * 0.6, 0); room.stir(); UIAccessibility.post(notification: .pageScrolled, argument: nil); return true
  }
  override func accessibilityPerformEscape() -> Bool { guard let e = room?.engine else { return false }; warren_key(e.w, "escape"); room?.stir(); return true }
}
