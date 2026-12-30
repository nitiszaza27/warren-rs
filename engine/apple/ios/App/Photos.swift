// Photos: chosen, taken or pasted, made small on the phone before they go anywhere.
import AVFoundation
import PhotosUI
import UIKit
import UniformTypeIdentifiers

@MainActor final class Photos: NSObject, PHPickerViewControllerDelegate, UIImagePickerControllerDelegate, UINavigationControllerDelegate, UIAdaptivePresentationControllerDelegate, UIDocumentPickerDelegate {
  private weak var room: Room?
  init(_ r: Room) { room = r }

  static let camera = UIImagePickerController.isSourceTypeAvailable(.camera)
  /// A song of theirs, from wherever they keep files.
  func song() { guard let room, room.presentedViewController == nil else { return }; let v = UIDocumentPickerViewController(forOpeningContentTypes: [.audio], asCopy: true); v.delegate = self; tuning = true; room.present(v, animated: true) }
  /// What is chosen now is the song of their page, and not files to send.
  private var tuning = false
  /// `most` at once; `from`: "camera", "shelf" (those there are), or "any": then it is asked which.
  /// `files`: any other file may go there too.
  func pick(_ most: Int, _ from: String, files: Bool = false) {
    guard let room, room.presentedViewController == nil else { return none() }
    let board = UIPasteboard.general.hasImages; if from == "camera", Self.camera { return shoot() }; if from == "shelf" || !Self.camera && !board && !files { return library(most) }
    let a = UIAlertController(title: nil, message: nil, preferredStyle: .actionSheet)
    if Self.camera { a.addAction(UIAlertAction(title: say("ถ่ายรูป", "Take a Photo"), style: .default) { _ in self.shoot() }) }
    a.addAction(UIAlertAction(title: say("เลือกจากคลังรูป", "Choose from Library"), style: .default) { _ in self.library(most) })
    if files { a.addAction(UIAlertAction(title: say("เลือกไฟล์", "Choose a File"), style: .default) { _ in self.papers(most) }) }
    if board { a.addAction(UIAlertAction(title: say("วางรูปที่คัดลอกไว้", "Paste a Photo"), style: .default) { _ in self.paste(most) }) }
    a.addAction(UIAlertAction(title: say("ยกเลิก", "Cancel"), style: .cancel) { _ in self.none() }); a.popoverPresentationController?.sourceView = room.canvas; a.popoverPresentationController?.sourceRect = room.pressed; room.present(a, animated: true)
  }
  /// Nothing was chosen after all.
  private func none() { room?.engine?.ready(0) { _ in } }
  func presentationControllerDidDismiss(_ p: UIPresentationController) { none() }
  /// The system's own list, which shows every photo and gives the app only those that are chosen: nothing to ask permission for.
  private func library(_ most: Int) { var c = PHPickerConfiguration(); c.filter = .any(of: [.images, .videos]); c.selectionLimit = max(1, most); c.selection = .ordered; c.preferredAssetRepresentationMode = .compatible; if #available(iOS 27, *) { c.metadataOptions = [.removeLocation, .removeCaptions, .removeKeywords] }; let v = PHPickerViewController(configuration: c); v.delegate = self; v.presentationController?.delegate = self; room?.present(v, animated: true) }
  /// The system's own list of files, which gives the app a copy of those that are chosen.
  private func papers(_ most: Int) { let v = UIDocumentPickerViewController(forOpeningContentTypes: [.data], asCopy: true); v.allowsMultipleSelection = most > 1; v.delegate = self; tuning = false; self.most = most; room?.present(v, animated: true) }
  private var most = 10
  func documentPicker(_ p: UIDocumentPickerViewController, didPickDocumentsAt all: [URL]) {
    guard tuning else { room?.engine?.add(photos: Array(all.prefix(most))); return }
    guard let u = all.first, let e = room?.engine else { return }; Task { await e.add(song: u); try? FileManager.default.removeItem(at: u) }
  }
  func documentPickerWasCancelled(_ p: UIDocumentPickerViewController) { if !tuning { none() } }
  private func shoot() { let v = UIImagePickerController(); v.sourceType = .camera; v.delegate = self; v.modalPresentationStyle = .fullScreen; room?.present(v, animated: true) }
  func paste(_ most: Int = 10) { hand(UIPasteboard.general.itemProviders.filter { $0.hasItemConformingToTypeIdentifier(UTType.image.identifier) }.prefix(most).map { $0 }) }

  func picker(_ p: PHPickerViewController, didFinishPicking all: [PHPickerResult]) { p.dismiss(animated: true); hand(all.map(\.itemProvider)) }
  /// In the order they were chosen, one at a time: ten large ones at once are more than an old phone can hold. Their places are held from
  /// the start; what cannot be read says so. What it was taken with, when and where stays here: Engine keeps only what Clean.swift lets through.
  private func hand(_ all: [NSItemProvider]) {
    room?.engine?.ready(all.count) { [weak self] i in guard let e = self?.room?.engine else { return }; let p = all[i]
      if p.hasItemConformingToTypeIdentifier(UTType.movie.identifier) { if let u = await Self.film(p) { await e.add(film: u); try? FileManager.default.removeItem(at: u) } else { e.none() } } else if let d = await Self.data(p) { await e.add(photo: d) } else { e.none() } }
  }
  private static func data(_ p: NSItemProvider) async -> Data? { await withCheckedContinuation { c in p.loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { d, _ in c.resume(returning: d) } } }
  /// The system gives a film as a file that is gone when it returns: it is put aside until it has been made small.
  private static func film(_ p: NSItemProvider) async -> URL? { await withCheckedContinuation { c in p.loadFileRepresentation(forTypeIdentifier: UTType.movie.identifier) { u, _ in let to = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".mov"); c.resume(returning: u.flatMap { (try? FileManager.default.copyItem(at: $0, to: to)).map { to } }) } } }

  func imagePickerController(_ p: UIImagePickerController, didFinishPickingMediaWithInfo i: [UIImagePickerController.InfoKey: Any]) { p.dismiss(animated: true); guard let d = (i[.originalImage] as? UIImage)?.jpegData(compressionQuality: 0.95) else { return none() }; room?.engine?.add(pictures: [d]) }
  func imagePickerControllerDidCancel(_ p: UIImagePickerController) { p.dismiss(animated: true); none() }
}
