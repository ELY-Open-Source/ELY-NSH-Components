// The targets sheet: one component's real snapshots on six platforms, scrubbed through 0001–2640 on a tick dial.
import { T1, T2, clamp, copy, data, decode, galleryUrl, intent, pad, stepper, visible } from "./core.js";

const TARGETS = ["ios", "android", "macos", "windows", "linux", "web"];
// Native snapshot sizes, used for the plate until its image says otherwise.
const SIZES = { ios: [1206, 2622], android: [1344, 2992], macos: [780, 1688], windows: [585, 1266], linux: [941, 1031], web: [390, 844] };
const FIRST = 344, SCAN_STEPS = 6, SETTLE = T1;
const chunk = (n) => data(`snap/${pad(Math.floor((n - 1) / 100))}`);

export async function mount(section) {
  const root = section.querySelector(".mount");
  root.innerHTML = `
    <div class="targets">
      <svg class="targets-defs" aria-hidden="true" width="0" height="0"><defs><pattern id="targets-hatch" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M-1 1L1-1M0 8L8 0M7 9L9 7" stroke="currentColor" stroke-width="1" shape-rendering="crispEdges"/></pattern></defs></svg>
      <div class="targets-id">
        <span class="targets-no" aria-hidden="true">&nbsp;</span>
        <p class="targets-what"><span class="targets-name">&nbsp;</span><span class="targets-domain label dim">&nbsp;</span></p>
      </div>
      <div class="targets-dial" role="slider" tabindex="0" aria-label="${copy("section.targets")}" aria-valuemin="1">
        <svg class="targets-ticks" aria-hidden="true"><path class="minor"/><path class="lit"/><path class="major"/></svg>
        <i class="targets-ghost" aria-hidden="true"><span class="label"></span></i>
        <i class="targets-thumb" aria-hidden="true"></i>
      </div>
      <ol class="targets-plates">
        ${TARGETS.map((t) => `
        <li class="targets-plate" data-target="${t}">
          <a class="targets-link">
            <span class="targets-label label">${copy("target." + t)}</span>
            <span class="targets-frame" style="aspect-ratio: ${SIZES[t][0]} / ${SIZES[t][1]}">
              <svg class="targets-hatch" aria-hidden="true"><rect width="100%" height="100%" fill="url(#targets-hatch)"/></svg>
              <img alt="" decoding="async" draggable="false"><img alt="" decoding="async" draggable="false">
              <i class="targets-scan" aria-hidden="true" hidden></i>
            </span>
          </a>
          <span class="targets-size label dim" data-secondary aria-hidden="true">&nbsp;</span>
        </li>`).join("")}
      </ol>
    </div>`;

  const dial = root.querySelector(".targets-dial"), ticks = dial.querySelector("svg");
  const [minorPath, litPath, majorPath] = ticks.querySelectorAll("path");
  const thumb = dial.querySelector(".targets-thumb"), ghost = dial.querySelector(".targets-ghost"), ghostNo = ghost.firstChild;
  const no = root.querySelector(".targets-no"), name = root.querySelector(".targets-name"), domainEl = root.querySelector(".targets-domain");
  const plates = [...root.querySelectorAll(".targets-plate")].map((el) => ({
    el, target: el.dataset.target, link: el.querySelector("a"), frame: el.querySelector(".targets-frame"),
    imgs: [...el.querySelectorAll("img")], scan: el.querySelector(".targets-scan"), size: el.querySelector(".targets-size"),
    front: 0, sha: undefined, cancel: null,
  }));
  intent(root.querySelector(".targets-plates"), 48);
  const catalog = await data("catalog");
  const total = catalog.names.length;
  dial.setAttribute("aria-valuemax", String(total));

  let n = FIRST, width = 0, domain = null, settle = 0, dragging = false, live = false;
  const domainOf = (k) => catalog.domains.find((d) => k >= d.first && k < d.first + d.count);
  const xOf = (k) => Math.round((k - 1) / (total - 1) * (width - 1));
  const kOf = (x) => clamp(Math.round(x / Math.max(1, width - 1) * (total - 1)) + 1, 1, total);

  function drawTicks() {
    let minor = "", lit = "", major = "";
    const h = ticks.clientHeight, step = [10, 20, 50, 100].find((s) => s * width / total >= 4) ?? 100;
    for (let k = 1; k <= total; k += step) {
      const x = xOf(k) + 0.5, d = domainOf(k), len = (k - 1) % 100 === 0 ? 16 : 8;
      if (d.first === k) continue;
      const seg = `M${x} ${h}V${h - len}`;
      if (d === domain) lit += seg; else minor += seg;
    }
    for (const d of catalog.domains) major += `M${xOf(d.first) + 0.5} ${h}V0`;
    major += `M${width - 0.5} ${h}V0M0 ${h - 0.5}H${width}`;
    minorPath.setAttribute("d", minor);
    litPath.setAttribute("d", lit);
    majorPath.setAttribute("d", major);
  }
  function layout() {
    width = Math.round(dial.clientWidth);
    ticks.setAttribute("viewBox", `0 0 ${width} ${ticks.clientHeight}`);
    drawTicks();
    thumb.style.transform = `translateX(${xOf(n)}px)`;
  }

  function complete(plate) {
    plate.cancel = null;
    const back = plate.imgs[1 - plate.front];
    back.style.clipPath = "";
    back.classList.replace("next", "front");
    plate.imgs[plate.front].classList.remove("front");
    plate.front = 1 - plate.front;
    plate.scan.hidden = true;
  }
  function finish(plate) {
    if (!plate.cancel) return;
    plate.cancel();
    complete(plate);
  }
  function blank(plate) {
    finish(plate);
    for (const img of plate.imgs) {
      img.removeAttribute("src");
      img.classList.remove("front");
    }
    plate.frame.style.aspectRatio = SIZES[plate.target].join(" / ");
    plate.size.textContent = "\u00a0";
  }
  function reveal(plate, img) {
    plate.frame.style.aspectRatio = `${img.naturalWidth} / ${img.naturalHeight}`;
    plate.size.textContent = `${img.naturalWidth} × ${img.naturalHeight}`;
    img.style.clipPath = "inset(0 0 100% 0)";
    img.classList.add("next");
    plate.scan.style.top = "0";
    plate.scan.hidden = false;
    let done = false;
    const cancel = stepper(SCAN_STEPS, T1, (k) => {
      img.style.clipPath = `inset(0 0 ${Math.round((1 - k) * 100)}% 0)`;
      plate.scan.style.top = `${Math.round(k * 100)}%`;
      if (k < 1) return;
      done = true;
      complete(plate);
    });
    if (!done) plate.cancel = cancel;
  }
  function show(plate, sha) {
    if (sha === plate.sha) return;
    plate.sha = sha;
    if (!sha) return blank(plate);
    finish(plate);
    const img = plate.imgs[1 - plate.front];
    img.src = `snap/${sha}.png`;
    img.decode().then(() => {
      if (plate.sha === sha) reveal(plate, img);
    }, () => {
      if (plate.sha === sha) blank(plate);
    });
  }

  const preloaded = new Set();
  function preload(k) {
    if (k < 1 || k > total) return;
    chunk(k).then((pages) => {
      for (const sha of Object.values(pages[pad(k, 4)] ?? {})) {
        if (preloaded.has(sha)) continue;
        preloaded.add(sha);
        new Image().src = `snap/${sha}.png`;
      }
    }, () => {});
  }
  function load() {
    const k = n;
    chunk(k).then((pages) => {
      if (k !== n) return;
      const shots = pages[pad(k, 4)] ?? {};
      for (const plate of plates) show(plate, shots[plate.target]);
      preload(k - 1);
      preload(k + 1);
    }, () => {
      if (k === n) for (const plate of plates) show(plate, undefined);
    });
  }

  function set(k, first = false) {
    k = clamp(Math.round(k), 1, total);
    if (k === n && !first) return;
    n = k;
    const number = pad(n, 4), label = catalog.names[n - 1], d = domainOf(n);
    no.textContent = number;
    name.textContent = label;
    domainEl.textContent = copy("domain." + d.key);
    dial.setAttribute("aria-valuenow", String(n));
    dial.setAttribute("aria-valuetext", `${number} ${label}`);
    thumb.style.transform = `translateX(${xOf(n)}px)`;
    for (const plate of plates) {
      plate.link.href = galleryUrl(n);
      plate.link.setAttribute("aria-label", `${copy("target." + plate.target)} ${number} ${label}`);
    }
    if (d !== domain) {
      domain = d;
      if (width) drawTicks();
    }
    clearTimeout(settle);
    if (live) settle = setTimeout(load, dragging ? T2 : SETTLE);
  }

  dial.addEventListener("keydown", (e) => {
    const moves = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 10, PageDown: -10 };
    if (e.key === "Home") set(1);
    else if (e.key === "End") set(total);
    else if (e.key in moves) set(n + moves[e.key]);
    else return;
    e.preventDefault();
  });
  const at = (e) => kOf(e.clientX - dial.getBoundingClientRect().left);
  dial.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    dragging = true;
    dial.setPointerCapture(e.pointerId);
    dial.classList.add("held");
    set(at(e));
  });
  dial.addEventListener("pointermove", (e) => {
    const k = at(e);
    if (dragging) set(k);
    ghost.style.transform = `translateX(${xOf(k)}px)`;
    ghostNo.textContent = pad(k, 4);
  });
  const release = () => {
    if (!dragging) return;
    dragging = false;
    dial.classList.remove("held");
    clearTimeout(settle);
    if (live) load();
  };
  dial.addEventListener("pointerup", release);
  dial.addEventListener("pointercancel", release);
  dial.addEventListener("lostpointercapture", release);

  new ResizeObserver(layout).observe(dial);
  set(FIRST, true);
  // The first snapshots download once the sheet is a screen away and reveal once it is a fifth on screen.
  visible(root, () => preload(FIRST), null, "100% 0px", true);
  visible(root, () => {
    live = true;
    load();
    decode(no, no.textContent, 6);
  }, null, "0px 0px -20% 0px", true);
}
