// What stands on the screen until the engine is there. The page comes with something true already (worker/routes/engine.ts chooses):
// the bar and the tabs where the engine draws them, or the picture of the page that was asked for; and for whoever is not signed in the shape of the way in.
// Whoever was here before sees their own window as they left it. When what the engine shows is all there, this fades.
const LONGEST = 12000
/** Where only the shape of a place stands there (index.html, .bones): as soon as the place itself is there it is seen, and its pictures come into it. */
const SOON = 350
/** Where a picture of it stands there: this much is given to what is still on its way, so that one slow photograph does not keep anybody from the place. */
const PATIENT = 1500

/** `box` the element; `press(x, y)` does what was pressed meanwhile; `gone()` when it is over. */
export function opening({ box, press, gone, now = () => performance.now() }) {
  let on = true, since = 0, still = 0, tap = null, placed = 0
  /** how long it stays over the place itself while pictures are still on their way (the window as they left it: until they are all there) */
  const stays = () => (box.querySelector('.last') ? LONGEST : box.classList.contains('bare') || box.classList.contains('front') ? SOON : PATIENT)
  // (once the engine is there nobody waits for the last picture: a press or a turn of the wheel is for the engine)
  box.addEventListener('pointerup', (e) => { tap = [e.clientX, e.clientY]; if (since) end() }); box.addEventListener('wheel', () => since && end(), { passive: true })
  function end() {
    if (!on) return
    on = false; box.classList.add('gone'); setTimeout(() => box.remove(), 400); gone(); if (tap) press(...tap)
  }
  return {
    get on() { return on },
    /** Called with every frame. `under`: how many of the things on the screen are still on their way. `there`: is it the place that was asked for? */
    frame(under, there = true) { if (!on) return; since ||= now(); still = under || !there ? 0 : still + 1; if (there) placed ||= now(); if (still > 2 || now() - since > LONGEST || (placed && now() - placed > stays())) end() },
    end,
  }
}

/** May the window be kept as it is now? `said` is what the engine would read aloud (App::spoken): no tabs means a sheet lies over it,
 *  and a chat can be a small window over any place, or part of somebody's page. `quiet`: ms since anything came, as a notice shows how a message begins. */
export const plain = (said, quiet) => quiet > 6000 && said.some((s) => s.kind === 'tab') && !said.some((s) => s.kind === 'message' || s.kind === 'field')

/** The window as it was left, kept (keep.js) for whoever it belongs to: `about` says where and how large (`plain` says when). */
export function last({ kept, box }) {
  const same = (a, b) => a.at === b.at && a.dark === b.dark && a.w === b.w && Math.abs(a.h - b.h) < 120
  let had = false
  return {
    async show(about) {
      try {
        const was = await kept.get('last'); if (!was) return
        had = true; if (!same(was.about, about) || !box.isConnected) return
        const i = new Image(); i.className = 'last'; i.alt = ''; i.src = URL.createObjectURL(was.blob); await i.decode(); i.style.height = `${was.about.h}px`; box.append(i)
      } catch {}
    },
    keep(canvas, about) { if (!about.at.startsWith('/app/chat')) { const k = kept.key; canvas.toBlob((b) => { if (b && k === kept.key) { had = true; kept.put('last', b, about) } }, 'image/webp', 0.72) } },
    forget() { if (had) { had = false; kept.drop('last') } box.querySelector('.last')?.remove() },
  }
}
