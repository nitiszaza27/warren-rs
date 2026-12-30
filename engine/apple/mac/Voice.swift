// The picture has no words VoiceOver could find: unseen elements lie over it, made from what the engine knows (core/src/app/spoken.rs).
import AppKit

final class Spoken: NSAccessibilityElement {
  weak var voice: Voice?; var said: Said
  init(_ s: Said, _ v: Voice, in view: NSView) { said = s; voice = v; super.init(); setAccessibilityParent(view); wear(s, view) }
  func wear(_ s: Said, _ view: NSView) {
    said = s; setAccessibilityIdentifier(s.id); setAccessibilityEnabled(true)
    // a view that counts from its top edge; what is asked for counts from the bottom one
    setAccessibilityFrameInParentSpace(NSRect(x: s.at[0], y: view.bounds.height - s.at[1] - s.at[3], width: s.at[2], height: s.at[3]))
    switch s.kind {
    case "button": setAccessibilityRole(.button); setAccessibilityLabel(s.words)
    case "tab": setAccessibilityRole(.radioButton); setAccessibilityLabel(s.words); setAccessibilityValue(s.on ? 1 : 0)
    case "field": setAccessibilityRole(.textField); setAccessibilityLabel(s.words)
    default: setAccessibilityRole(.staticText); setAccessibilityValue(s.words)
    }
  }
  override func accessibilityPerformPress() -> Bool { MainActor.assumeIsolated { voice?.press(said) ?? false } }
}

@MainActor final class Voice {
  private weak var view: Room?
  private var all: [Spoken] = [], made = 0.0
  init(_ v: Room) { view = v }
  func now() -> [Spoken] {
    guard let view else { return [] }; let t = CACurrentMediaTime(); guard t - made > 0.25 else { return all }; made = t
    // the same one stays for as long as it is there, so whoever listens to it is not thrown elsewhere
    var old = Dictionary(all.map { ($0.said.id, $0) }, uniquingKeysWith: { a, _ in a }); all = view.said().map { s in if let o = old.removeValue(forKey: s.id) { if o.said != s { o.wear(s, view) }; return o }; return Spoken(s, self, in: view) }; return all
  }
  func press(_ s: Said) -> Bool { guard s.kind != "words" else { return false }; view?.press(Float(s.at[0] + s.at[2] / 2), Float(s.at[1] + s.at[3] / 2)); return true }
}
