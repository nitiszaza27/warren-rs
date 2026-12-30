// What is typed over several lines where a post hangs (core/src/app/writing.rs): lines as long and as far apart as the engine has them, so
// that nothing moves when the keyboard takes over from the picture. And pictures: pasted, wherever one writes.
import AppKit
import UniformTypeIdentifiers

/// The pictures that lie on a board: files first, else what a program put there.
@MainActor enum Pictures {
  static func files(_ b: NSPasteboard) -> [URL] { (b.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []).filter { (try? $0.resourceValues(forKeys: [.isRegularFileKey]))?.isRegularFile == true } }
  /// (a program that copies words often lays a picture of them beside them: words are words)
  static func loose(_ b: NSPasteboard) -> Data? { b.string(forType: .string) != nil ? nil : [NSPasteboard.PasteboardType("public.jpeg"), .png, NSPasteboard.PasteboardType("com.compuserve.gif"), .tiff].lazy.compactMap { b.data(forType: $0) }.first }
  static func on(_ b: NSPasteboard) -> Bool { !files(b).isEmpty || loose(b) != nil }
}

/// The system's editor, which gives a picture to the app and keeps the words.
class Letters: NSTextView {
  /// Takes what lies on the board when it is a picture.
  var takes: () -> Bool = { false }
  override func paste(_ s: Any?) { if !takes() { pasteAsPlainText(s) } }
  override func validateUserInterfaceItem(_ i: NSValidatedUserInterfaceItem) -> Bool { i.action == #selector(paste(_:)) && Pictures.on(Drive.board) || super.validateUserInterfaceItem(i) }
}

final class Page: Letters {
  /// It is written in now, or not any more; and what came of it.
  var writes: (Bool) -> Void = { _ in }
  override func becomeFirstResponder() -> Bool { let ok = super.becomeFirstResponder(); if ok { writes(true) }; return ok }
  override func resignFirstResponder() -> Bool { let ok = super.resignFirstResponder(); if ok { writes(false) }; return ok }
  /// Until it is written in it is only a picture: the engine gets what is pressed there.
  override func hitTest(_ p: NSPoint) -> NSView? { window?.firstResponder === self ? super.hitTest(p) : nil }
  // the whole of it is as high as its lines: what turns the wheel turns the page it lies on
  override func scrollWheel(with e: NSEvent) { superview?.superview?.scrollWheel(with: e) }

  /// Some letters reach out of their line, over it most of all (a vowel and a tone on a tall one): so much more than the lines there is of it on every side.
  static let over = NSSize(width: 10, height: 18)
  convenience init(_ of: NSTextViewDelegate) {
    self.init(frame: .zero); delegate = of; drawsBackground = false; isRichText = false; importsGraphics = false; allowsUndo = true; textContainerInset = Page.over; textContainer?.lineFragmentPadding = 0; textLayoutManager?.usesFontLeading = false
    textContainer?.widthTracksTextView = true; textContainer?.heightTracksTextView = false; isVerticallyResizable = false; isHorizontallyResizable = false; focusRingType = .none
  }
  private var of: Field?, look = "", all: [NSAttributedString.Key: Any] = [:]
  /// Every line as far from the next as the engine has it, whatever was typed or pasted. (Not while a word is still being put together.)
  func same() { guard !hasMarkedText(), let s = textStorage else { return }; if s.length > 0, let of { of.dressed(s, all) }; typingAttributes = all }
  func wear(_ f: Field, _ px: CGFloat) {
    let key = "\(f.face) \(f.size) \(f.ink) \(f.bold) \(f.lead) \(f.latin)"; of = f
    if key != look, f.ink.count == 3 {
      look = key; let ink = NSColor(srgbRed: f.ink[0], green: f.ink[1], blue: f.ink[2], alpha: 1), letters = Type.font(f.face, f.size, bold: f.bold, thai: f.thai) as NSFont, lead = f.line(px), p = NSMutableParagraphStyle(); p.minimumLineHeight = lead; p.maximumLineHeight = lead; p.lineBreakMode = .byWordWrapping
      all = [.font: letters, .foregroundColor: ink, .paragraphStyle: p]
      font = letters; textColor = ink; defaultParagraphStyle = p; insertionPointColor = ink; appearance = NSAppearance(named: 0.3 * f.ink[0] + 0.59 * f.ink[1] + 0.11 * f.ink[2] > 0.5 ? .darkAqua : .aqua); same()
    }
    if string != f.text, !hasMarkedText() { textStorage?.setAttributedString(NSAttributedString(string: f.text, attributes: all)); same(); setSelectedRange(NSRange(location: (f.text as NSString).length, length: 0)); undoManager?.removeAllActions(withTarget: textStorage as Any) }
  }
  /// The upper and the lower end of the caret, from the top of the first line.
  var caret: (Float, Float)? {
    guard let window else { return nil }; let r = convert(window.convertFromScreen(firstRect(forCharacterRange: selectedRange(), actualRange: nil)), from: nil); guard r.height > 0, r.minY.isFinite else { return nil }; return (Float(r.minY - Page.over.height), Float(r.maxY - Page.over.height))
  }
}
