// The five keys in the system's own glass. It lies over the engine's picture, so it bends what really goes on under it; fingers go through it to the
// engine, which knows where each key is, and VoiceOver hears of them from there as well.
import UIKit

@available(iOS 26.0, *) final class Glass: UIVisualEffectView {
  private let here = UIView()
  private var cells: [Cell] = [], now: Bar?
  private let e: Engine
  init(_ e: Engine) {
    self.e = e; let g = UIGlassEffect(style: .regular); g.isInteractive = false; super.init(effect: g); isUserInteractionEnabled = false; accessibilityElementsHidden = true
    cornerConfiguration = .capsule(); here.backgroundColor = .label.withAlphaComponent(0.1); contentView.addSubview(here); alpha = 0
  }
  required init?(coder: NSCoder) { nil }
  /// Nil: something lies over the keys, and the engine paints them itself.
  func show(_ b: Bar?) {
    guard let b else { layer.removeAllAnimations(); alpha = 0; return }
    let r = CGRect(x: b.at[0], y: b.at[1], width: b.at[2], height: b.at[3]); if frame != r { frame = r }; let was = now; now = b
    overrideUserInterfaceStyle = b.dark ? .dark : .light; if cells.count != b.keys.count { cells.forEach { $0.removeFromSuperview() }; cells = b.keys.map { _ in Cell() }; cells.forEach(contentView.addSubview) }
    let w = (r.width - 8) / CGFloat(max(b.keys.count, 1)); let own = UIColor(red: b.own[0], green: b.own[1], blue: b.own[2], alpha: 1)
    for (n, k) in b.keys.enumerated() { let f = CGRect(x: 4 + w * CGFloat(n), y: 4, width: w, height: r.height - 8); if cells[n].bounds.size != f.size { cells[n].transform = .identity; cells[n].frame = f }; if was?.keys.indices.contains(n) != true || was?.keys[n] != k || was?.own != b.own || was?.dark != b.dark { cells[n].show(k, own, b.dark, e) } }
    if let n = b.keys.firstIndex(where: \.on) {
      let f = CGRect(x: 4 + w * CGFloat(n), y: 4, width: w, height: r.height - 8); here.layer.cornerRadius = f.height / 2; here.layer.cornerCurve = .continuous
      if here.frame != f { if alpha > 0, !UIAccessibility.isReduceMotionEnabled { UIView.animate(withDuration: 0.38, delay: 0, usingSpringWithDamping: 0.74, initialSpringVelocity: 0.3, options: [.beginFromCurrentState]) { self.here.frame = f } } else { here.frame = f } }; here.isHidden = false
    } else { here.isHidden = true }
    if alpha < 1 { UIView.animate(withDuration: 0.14, delay: 0, options: [.beginFromCurrentState]) { self.alpha = 1 } }
  }

  /// One key: its sign, the word under it, and how many wait behind it.
  private final class Cell: UIView {
    private let sign = UIImageView(), emoji = UILabel(), word = UILabel(), many = UILabel()
    override init(frame: CGRect) {
      super.init(frame: frame); sign.contentMode = .scaleAspectFit; emoji.font = .systemFont(ofSize: 22); emoji.textAlignment = .center; word.font = Type.font("", 10, bold: true) as UIFont; word.textAlignment = .center; word.adjustsFontSizeToFitWidth = true; word.minimumScaleFactor = 0.8; word.layer.shadowRadius = 2.5; word.layer.shadowOpacity = 1; word.layer.shadowOffset = .zero
      many.font = .monospacedDigitSystemFont(ofSize: 11, weight: .bold); many.textAlignment = .center; many.textColor = .white; many.backgroundColor = UIColor(red: 0.898, green: 0.098, blue: 0.247, alpha: 1); many.clipsToBounds = true; [sign, emoji, word, many].forEach(addSubview)
    }
    required init?(coder: NSCoder) { nil }
    override func layoutSubviews() {
      super.layoutSubviews(); let m = bounds.midX; sign.frame = CGRect(x: m - 14, y: 4, width: 28, height: 28); emoji.frame = CGRect(x: m - 20, y: 3, width: 40, height: 30); word.frame = CGRect(x: 1, y: 33, width: bounds.width - 2, height: 14)
      let t = many.text ?? "", w = t.isEmpty ? 9 : max(17, many.intrinsicContentSize.width + 8), h: CGFloat = t.isEmpty ? 9 : 17; many.frame = CGRect(x: m + 6, y: t.isEmpty ? 5 : 1, width: w, height: h); many.layer.cornerRadius = h / 2
    }
    func show(_ k: Bar.Key, _ own: UIColor, _ dark: Bool, _ e: Engine) { // (told, not asked: glass turns its own traits over by what lies under it)
      let ink = k.on ? own : dark ? UIColor.white : UIColor.black; word.text = k.word; word.textColor = ink; /* (glass over a dark page is dark: a word has a little of its own ground round it) */ word.layer.shadowColor = (dark ? UIColor.black : UIColor.white).cgColor; let art = k.sign.hasPrefix("era/"); emoji.isHidden = k.line || art; sign.isHidden = !(k.line || art)
      if k.line { sign.image = Glass.sign(k.sign, 25, traitCollection.displayScale); sign.tintColor = ink; sign.contentMode = .center } else if art { sign.image = UIImage(contentsOfFile: e.url(k.sign).path); sign.contentMode = .scaleAspectFit } else { emoji.text = k.sign }
      many.isHidden = k.n == 0 && !k.dot; many.text = k.n == 0 ? "" : k.n > 99 ? "99+" : String(k.n); setNeedsLayout()
      let t: CGAffineTransform = k.down ? .init(scaleX: 0.88, y: 0.88) : .identity; if transform != t { UIView.animate(withDuration: k.down ? 0.1 : 0.3, delay: 0, usingSpringWithDamping: k.down ? 1 : 0.55, initialSpringVelocity: 0, options: [.beginFromCurrentState]) { self.transform = t } }
    }
  }
  /// Our own signs, as the engine draws them: covered points in black, for the system to colour.
  private static var signs: [String: UIImage] = [:]
  private static func sign(_ path: String, _ size: CGFloat, _ px: CGFloat) -> UIImage? {
    if let i = signs[path] { return i }; let n = Int((size * px).rounded()); var a = [UInt8](repeating: 0, count: n * n); warren_sign(path, UInt32(n), &a)
    var all = [UInt8](repeating: 0, count: n * n * 4); for (k, v) in a.enumerated() { all[k * 4 + 3] = v }
    guard let d = CGDataProvider(data: Data(all) as CFData), let c = CGImage(width: n, height: n, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: n * 4, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue), provider: d, decode: nil, shouldInterpolate: true, intent: .defaultIntent) else { return nil }
    let i = UIImage(cgImage: c, scale: px, orientation: .up).withRenderingMode(.alwaysTemplate); signs[path] = i; return i
  }
}
