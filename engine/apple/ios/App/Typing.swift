// Typing belongs to the system: Thai and Japanese input, dictation, autocorrect, paste, passwords. These are real text fields without
// a look, laid exactly where the engine has drawn one.
import UIKit

/// Until it is being typed in, a field is only a picture: a touch goes through it to the engine.
final class OneLine: UITextField {
  override func point(inside p: CGPoint, with e: UIEvent?) -> Bool { isFirstResponder && bounds.insetBy(dx: -8, dy: -8).contains(p) }
}
/// A page is seen through it, as much as there is room for; for everything else it is as large as the screen. It is not there itself.
final class Hole: UIView { override func point(inside p: CGPoint, with e: UIEvent?) -> Bool { (!clipsToBounds || bounds.contains(p)) && subviews.contains { $0.point(inside: convert(p, to: $0), with: e) } } }
final class ManyLines: UITextView {
  var photos: () -> Void = {}
  override func point(inside p: CGPoint, with e: UIEvent?) -> Bool { isFirstResponder && bounds.insetBy(dx: -8, dy: -4).contains(p) }
  /// A photo can be pasted into what you say.
  override func canPerformAction(_ a: Selector, withSender s: Any?) -> Bool { a == #selector(paste(_:)) && UIPasteboard.general.hasImages ? true : super.canPerformAction(a, withSender: s) }
  override func paste(_ s: Any?) { UIPasteboard.general.hasImages && !UIPasteboard.general.hasStrings ? photos() : super.paste(s) }
}

@MainActor final class Typing: NSObject, UITextFieldDelegate, UITextViewDelegate {
  /// What is typed so far, and whether that is all.
  var typed: (String, Bool) -> Void = { _, _ in }
  /// The keyboard is here for this field, or no longer is.
  var typing: (Bool) -> Void = { _ in }
  /// Where the caret stands on a page, from the top of it: the page is moved so that it stays in sight.
  var caret: (CGFloat, CGFloat) -> Void = { _, _ in }
  let many = ManyLines()
  private let hole = Hole()
  private var worn: [NSAttributedString.Key: Any] = [:]
  /// Some letters reach out of their line, over it most of all (a vowel and a tone on a tall one): so much more than its lines there is of a page on every side.
  private static let over = CGSize(width: 10, height: 18)
  private let one = OneLine(), secret = OneLine()
  private var field: Field?, look = "", kind = "", moving = false
  /// A password the system filled in along with the name, before the engine has come to asking for it.
  private var ahead = ""

  init(in v: UIView) {
    super.init()
    for t in [one, secret] { t.borderStyle = .none; t.backgroundColor = .clear; t.delegate = self; t.isHidden = true; t.addTarget(self, action: #selector(changed(_:)), for: .editingChanged) }
    secret.isSecureTextEntry = true
    many.backgroundColor = .clear; many.textContainerInset = .zero; many.textContainer.lineFragmentPadding = 0; many.textLayoutManager?.usesFontLeading = false; many.delegate = self; many.isHidden = true; many.showsVerticalScrollIndicator = false; many.clipsToBounds = false; hole.frame = v.bounds; v.addSubview(hole); for t in [one, secret, many] as [UIView] { hole.addSubview(t) }
    drag.maximumNumberOfTouches = 1; drag.isEnabled = false; many.addGestureRecognizer(drag)
  }
  /// A finger that goes over a page moves it, as it does beside the words.
  let drag = UIPanGestureRecognizer()
  private func view(_ f: Field?) -> UIView & UITextInput { guard let f else { return one }; return f.secret ? secret : f.lines ? many : one }
  private var now: UIView & UITextInput { view(field) }
  /// For whoever listens: the field itself, so that every letter is heard as it is typed. `words`: what stands in it, or what it is for.
  func heard(_ s: Said) -> UIView? {
    guard let f = field, s.id == "field-\(f.id)" else { return nil }; let v = now
    let none = ((v as? UITextField)?.text ?? (v as? UITextView)?.text ?? "").isEmpty; if !none || f.text.isEmpty { v.accessibilityLabel = none ? s.words : nil }; v.accessibilityIdentifier = s.id; return v
  }
  /// Is it a page that is written on?
  var paging: Bool { field?.page == true && many.isFirstResponder }
  var on: Bool { one.isFirstResponder || secret.isFirstResponder || many.isFirstResponder }

  /// The field as the engine has it now.
  func show(_ f: Field?) {
    let was = now, writing = on, new = view(f), other = f?.id != field?.id
    // (out of sight at once: the engine has painted on already, and the keyboard takes its time to go)
    field = f; guard let f else { for v in [one, secret, many] as [UIView] { v.isHidden = true }; if writing { CATransaction.flush(); was.resignFirstResponder() }; return }
    if was !== new { look = ""; kind = "" }
    wear(f, new); manner(f, new)
    let size = f.size, px = max(1, new.traitCollection.displayScale), lead = f.line(px), lift = f.lines ? f.lift(px) : 0
    let band = f.cut.map { CGRect(x: 0, y: $0.top, width: hole.superview?.bounds.width ?? 0, height: $0.foot - $0.top) } ?? hole.superview?.bounds ?? .zero, cut = f.page || f.cut != nil
    if hole.frame != band { hole.frame = band }; if hole.clipsToBounds != cut { hole.clipsToBounds = cut }; if drag.isEnabled != f.page { many.isScrollEnabled = !f.page; drag.isEnabled = f.page; many.textContainerInset = f.page ? UIEdgeInsets(top: Typing.over.height, left: Typing.over.width, bottom: Typing.over.height, right: Typing.over.width) : .zero }
    // as wide as the engine measured, so both break a line in the same place
    let o = Typing.over, r = f.page ? CGRect(x: f.x - o.width, y: f.y - band.minY - o.height - lift, width: f.w + o.width * 2, height: max(f.h, lead) + o.height * 2) : f.lines ? CGRect(x: f.x, y: f.y - band.minY - lift, width: f.w, height: max(f.h, lead) + 2) : CGRect(x: f.x, y: f.y - band.minY - 6, width: f.w, height: (f.h < size * 2 ? f.h : lead) + 12)
    if new.frame != r { new.frame = r }
    new.isHidden = false
    // moving from one to the next, the keyboard stays where it is
    if was !== new { if writing { moving = true; new.becomeFirstResponder(); moving = false }; was.isHidden = true }
    for v in [one, secret, many] as [UIView] where v !== new && !(v === secret && f.id == "login") { v.isHidden = true }
    // the name and the password together, for the system's own list of passwords
    if f.id == "login" { secret.isHidden = false; secret.alpha = 0.02; secret.frame = CGRect(x: r.minX, y: r.maxY + 8, width: r.width, height: r.height); secret.textContentType = .password } else { secret.alpha = 1 }
    if f.id == "pass", other, f.text.isEmpty, !ahead.isEmpty { secret.text = ahead; ahead = ""; typed(secret.text ?? "", false); return }
    if new.markedTextRange == nil { put(f.text, new) }; if f.page { placed() }
  }
  private var told: (CGFloat, CGFloat) = (-1, -1)
  private func placed() { guard field?.page == true, many.isFirstResponder, let at = many.selectedTextRange?.end else { return }; let r = many.caretRect(for: at); guard r.height > 0, r.minY.isFinite, (r.minY, r.maxY) != told else { return }; told = (r.minY, r.maxY); caret(r.minY - Typing.over.height, r.maxY - Typing.over.height) }
  private func put(_ t: String, _ v: UIView) {
    if let v = v as? UITextField, v.text != t { v.text = t }
    if v === many, many.text != t { many.attributedText = said(t); many.typingAttributes = worn }
  }
  private func said(_ t: String) -> NSAttributedString { let s = NSMutableAttributedString(string: t); field?.dressed(s, worn); return s }
  private func wear(_ f: Field, _ v: UIView) {
    let key = "\(f.face) \(f.size) \(f.ink) \(f.bold) \(f.lead) \(f.latin) \(f.night)"; guard key != look, f.ink.count == 3 else { return }; look = key
    let ink = UIColor(red: f.ink[0], green: f.ink[1], blue: f.ink[2], alpha: 1), font = Type.font(f.face, f.size, bold: f.bold, thai: f.thai) as UIFont, light = 0.3 * f.ink[0] + 0.59 * f.ink[1] + 0.11 * f.ink[2] > 0.5, dark = f.page ? f.night : light // (it goes with what it touches: on a page that is the app about it)
    v.tintColor = ink; (v as? UITextField)?.keyboardAppearance = dark ? .dark : .light
    if let v = v as? UITextField { v.font = font; v.textColor = ink } else {
      let p = NSMutableParagraphStyle(), lead = f.line(max(1, v.traitCollection.displayScale)); p.minimumLineHeight = lead; p.maximumLineHeight = lead; p.lineBreakMode = .byWordWrapping
      if many.keyboardAppearance != (dark ? .dark : .light) { many.keyboardAppearance = dark ? .dark : .light; if many.isFirstResponder { many.reloadInputViews() } }; worn = [.font: font, .foregroundColor: ink, .paragraphStyle: p]
      // (a look changed in the middle of the words leaves the caret where it is)
      let t = many.text ?? "", at = many.selectedRange; many.attributedText = said(t); many.typingAttributes = worn; many.selectedRange = at
    }
  }
  private static let said: Set<String> = ["talk", "pop", "reply", "note"]
  /// Which keyboard, and what its large key says.
  private func manner(_ f: Field, _ v: UIView) {
    guard f.id != kind else { return }; kind = f.id
    let name = f.id == "login" || f.id == "a-user", mail = f.id == "a-mail" || f.id == "login", seek = f.id == "find" || f.id == "who", plain = name || mail || seek || f.secret
    let what: UITextContentType? = switch f.id { case "login": .username; case "a-user": .username; case "a-mail": .emailAddress; case "a-pass": .newPassword; case "a-name": .nickname; default: f.secret ? .password : nil }
    let last: UIReturnKeyType = Typing.said.contains(f.id) ? .send : seek ? .search : f.id == "pass" ? .go : name || mail || f.id.hasPrefix("a-") && !f.lines ? .next : f.lines ? .default : .done
    if let v = v as? UITextField {
      v.textContentType = what; v.keyboardType = mail ? .emailAddress : f.id == "a-born" ? .numbersAndPunctuation : f.id == "room-code" ? .numberPad : .default; v.returnKeyType = last; v.autocapitalizationType = plain ? .none : .sentences; v.autocorrectionType = plain ? .no : .default; v.spellCheckingType = plain ? .no : .default
    } else { many.returnKeyType = last; many.textContentType = what }
    if v.isFirstResponder { v.reloadInputViews() }
  }

  func focus() { guard field != nil else { return }; let v = now; v.isHidden = false; if !v.isFirstResponder { v.becomeFirstResponder() }
    if field?.id == "word" { v.selectedTextRange = v.textRange(from: v.beginningOfDocument, to: v.endOfDocument) } else { v.selectedTextRange = v.textRange(from: v.endOfDocument, to: v.endOfDocument) } }
  func blur() { for v in [one, secret, many] as [UIView] where v.isFirstResponder { v.resignFirstResponder() } }

  @objc private func changed(_ t: UITextField) { if t === secret, field?.secret != true { ahead = t.text ?? "" } else { typed(t.text ?? "", false) } }
  func textFieldShouldReturn(_ t: UITextField) -> Bool { typed(t.text ?? "", true); return false }
  func textFieldDidBeginEditing(_ t: UITextField) { typing(true) }
  func textFieldDidEndEditing(_ t: UITextField) { if !moving { typing(false) } }
  func textViewDidChange(_ t: UITextView) { if let f = field, f.mixed(t.text ?? ""), t.markedTextRange == nil { f.dressed(t.textStorage, worn); t.typingAttributes = worn }; typed(t.text ?? "", false); placed() }
  func textViewDidChangeSelection(_ t: UITextView) { placed() }
  func textViewDidBeginEditing(_ t: UITextView) { told = (-1, -1); typing(true); placed() }
  func textViewDidEndEditing(_ t: UITextView) { if !moving { typing(false) } }
  /// Shift and Return on a real keyboard: a new line where Return alone sends.
  var shift = false
  func textView(_ t: UITextView, shouldChangeTextIn r: NSRange, replacementText s: String) -> Bool { if s == "\n", !shift, Typing.said.contains(field?.id ?? "") { typed(t.text ?? "", true); return false }; return true }
}
