let wasm = null;
let currentSlide = 1;
let totalSlides = 1;
let viewMode = "single"; // "single" | "grid"
let lastSvg = "";
let lastHtml = "";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const elStatus = document.getElementById("wasm-status");
const elTemplate = document.getElementById("select-template");
const elTheme = document.getElementById("select-theme");
const elViewMode = document.getElementById("btn-view-mode");
const elShare = document.getElementById("btn-share");
const elOpenDeck = document.getElementById("btn-open-deck");
const elInput = document.getElementById("deck-input");
const elPrev = document.getElementById("btn-prev");
const elNext = document.getElementById("btn-next");
const elCounter = document.getElementById("slide-counter");
const elStage = document.getElementById("svg-stage");
const elDownloadHtml = document.getElementById("btn-download-html");
const elDownloadSvg = document.getElementById("btn-download-svg");
const elAuditSummary = document.getElementById("audit-summary");
const elAuditScore = document.getElementById("audit-score");
const elAuditFindings = document.getElementById("audit-findings");

function callWasm(fn, payload) {
  const bytes = encoder.encode(payload);
  const ptr = wasm.alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  const rc = fn(ptr, bytes.length);
  wasm.dealloc(ptr, bytes.length);
  const outPtr = wasm.result_ptr();
  const outLen = wasm.result_len();
  const text = decoder.decode(new Uint8Array(wasm.memory.buffer, outPtr, outLen));
  return { rc, text };
}

function encodeBase64Utf8(str) {
  const bytes = encoder.encode(str);
  let bin = "";
  for (let i = 0; i < bytes.length; i++) {
    bin += String.fromCharCode(bytes[i]);
  }
  return btoa(bin);
}

function decodeBase64Utf8(b64) {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    bytes[i] = bin.charCodeAt(i);
  }
  return decoder.decode(bytes);
}

function loadFromHash() {
  const hash = window.location.hash || "";
  const m = /deck=([^&]+)/.exec(hash);
  if (!m) return false;
  try {
    const raw = decodeBase64Utf8(decodeURIComponent(m[1]));
    const parsed = JSON.parse(raw);
    if (parsed.theme) elTheme.value = parsed.theme;
    if (parsed.markdown) elInput.value = parsed.markdown;
    return true;
  } catch (_) {
    return false;
  }
}

function loadTemplate(tpl) {
  if (!wasm) return;
  const res = callWasm(
    wasm.get_template_md,
    JSON.stringify({
      template: tpl,
      title: "slide-deck-skill Showcase",
      theme: elTheme.value
    })
  );
  if (res.rc === 0) {
    elInput.value = res.text;
    currentSlide = 1;
    renderAll();
  }
}

function renderAll() {
  if (!wasm) return;
  const markdown = elInput.value;
  const theme = elTheme.value;

  const auditRes = callWasm(wasm.audit_deck_json, JSON.stringify({ markdown }));
  if (auditRes.rc === 0) {
    const rep = JSON.parse(auditRes.text);
    totalSlides = Math.max(1, rep.slide_count || 1);
    if (currentSlide > totalSlides) currentSlide = totalSlides;
    elAuditSummary.textContent = rep.summary;
    elAuditScore.textContent = rep.score + "/100";
    elAuditFindings.innerHTML = "";
    for (const f of rep.findings) {
      const div = document.createElement("div");
      div.className = "audit-item " + (f.passed ? "ok" : "fail");
      div.textContent = (f.passed ? "PASS " : "FAIL ") + f.points + "/" + f.max_points + " · " + f.title;
      div.title = f.detail;
      elAuditFindings.appendChild(div);
    }
  }

  elCounter.textContent = viewMode === "grid" ? "Overview (" + totalSlides + " slides)" : "Slide " + currentSlide + " / " + totalSlides;

  const svgRes =
    viewMode === "grid"
      ? callWasm(wasm.render_grid_svg, JSON.stringify({ markdown, theme }))
      : callWasm(wasm.render_slide_svg, JSON.stringify({ markdown, theme, slide: currentSlide }));

  if (svgRes.rc === 0) {
    lastSvg = svgRes.text;
    elStage.innerHTML = svgRes.text;
  }

  const htmlRes = callWasm(wasm.build_deck_html, JSON.stringify({ markdown, theme }));
  if (htmlRes.rc === 0) {
    lastHtml = htmlRes.text;
  }
}

function downloadBlob(content, mime, filename) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

elTemplate.addEventListener("change", () => loadTemplate(elTemplate.value));
elTheme.addEventListener("change", renderAll);
elInput.addEventListener("input", renderAll);

elViewMode.addEventListener("click", () => {
  viewMode = viewMode === "single" ? "grid" : "single";
  elViewMode.textContent = viewMode === "single" ? "View: Single Slide" : "View: 6-Slide Grid";
  renderAll();
});

elPrev.addEventListener("click", () => {
  currentSlide = Math.max(1, currentSlide - 1);
  if (viewMode === "grid") {
    viewMode = "single";
    elViewMode.textContent = "View: Single Slide";
  }
  renderAll();
});

elNext.addEventListener("click", () => {
  currentSlide = Math.min(totalSlides, currentSlide + 1);
  if (viewMode === "grid") {
    viewMode = "single";
    elViewMode.textContent = "View: Single Slide";
  }
  renderAll();
});

elDownloadHtml.addEventListener("click", () => {
  if (lastHtml) downloadBlob(lastHtml, "text/html;charset=utf-8", "deck.html");
});

elDownloadSvg.addEventListener("click", () => {
  if (lastSvg) downloadBlob(lastSvg, "image/svg+xml;charset=utf-8", "slide-preview.svg");
});

elOpenDeck.addEventListener("click", () => {
  if (!lastHtml) return;
  const blob = new Blob([lastHtml], { type: "text/html;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  window.open(url, "_blank", "noopener");
});

elShare.addEventListener("click", async () => {
  const payload = JSON.stringify({ theme: elTheme.value, markdown: elInput.value });
  const hash = "#deck=" + encodeURIComponent(encodeBase64Utf8(payload));
  window.location.hash = hash;
  try {
    await navigator.clipboard.writeText(window.location.href);
    elShare.textContent = "Copied #deck= URL";
    setTimeout(() => { elShare.textContent = "Copy #deck= URL"; }, 1800);
  } catch (_) {}
});

async function init() {
  try {
    const resp = await fetch("slide_deck_wasm.wasm");
    const { instance } = await WebAssembly.instantiateStreaming(resp, {});
    wasm = instance.exports;
    elStatus.textContent = "Rust-WASM Ready · Offline";
    if (!loadFromHash()) {
      loadTemplate("tech-talk");
    } else {
      renderAll();
    }
  } catch (err) {
    elStatus.textContent = "WASM Load Error";
    elAuditSummary.textContent = String(err);
  }
}

init();
