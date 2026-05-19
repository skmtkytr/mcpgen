import init, { validate_yaml, generate, supported_languages } from "./wasm/mcpgen_wasm.js";

const $ = (id) => document.getElementById(id);
const yamlEl = $("yaml");
const validationEl = $("validation");
const tabsEl = $("tabs");
const contentEl = $("file-content");
const downloadBtn = $("download-btn");

const SAMPLE = `name: weather-server
version: 0.1.0
description: Demo weather server

tools:
  - name: get_weather
    description: Get the weather of a city
    input:
      type: object
      required: [city]
      properties:
        city:
          type: string
          description: City of interest
        date:
          type: string
          description: Date to query (optional)

  - name: list_cities
    description: List supported cities
`;

let currentFiles = [];
let currentTab = null;
let currentManifestName = "mcp-server";

await init();

// Seed editor on first load
if (!yamlEl.value) yamlEl.value = SAMPLE;

$("sample-btn").addEventListener("click", () => {
  yamlEl.value = SAMPLE;
  validate();
});

$("validate-btn").addEventListener("click", validate);
$("generate-btn").addEventListener("click", runGenerate);
downloadBtn.addEventListener("click", downloadZip);

function validate() {
  validationEl.textContent = "";
  validationEl.className = "status";
  let res;
  try {
    res = validate_yaml(yamlEl.value);
  } catch (e) {
    validationEl.textContent = `validate failed: ${e.message ?? e}`;
    validationEl.className = "status error";
    return null;
  }
  if (res.ok) {
    const m = res.manifest;
    const toolN = m.tools?.length ?? 0;
    const resN = m.resources?.length ?? 0;
    const promptN = m.prompts?.length ?? 0;
    validationEl.textContent = `OK · ${m.name} v${m.version} · ${toolN} tools, ${resN} resources, ${promptN} prompts`;
    validationEl.className = "status ok";
    return m;
  }
  validationEl.textContent = res.errors.map((e) => `• ${e}`).join("\n");
  validationEl.className = "status error";
  return null;
}

function runGenerate() {
  validationEl.textContent = "";
  validationEl.className = "status";
  let res;
  try {
    res = generate("rust", yamlEl.value);
  } catch (e) {
    validationEl.textContent = `generate failed: ${e.message ?? e}`;
    validationEl.className = "status error";
    return;
  }
  if (!res.ok) {
    validationEl.textContent = res.errors.map((e) => `• ${e}`).join("\n");
    validationEl.className = "status error";
    return;
  }
  currentFiles = res.files;
  const valid = validate();
  if (valid) currentManifestName = valid.name || "mcp-server";
  renderTabs();
  if (currentFiles.length > 0) {
    selectTab(0);
    downloadBtn.disabled = false;
  }
}

function renderTabs() {
  tabsEl.innerHTML = "";
  currentFiles.forEach((f, i) => {
    const b = document.createElement("button");
    b.className = "tab";
    b.textContent = f.path;
    b.addEventListener("click", () => selectTab(i));
    tabsEl.appendChild(b);
  });
}

function selectTab(i) {
  currentTab = i;
  Array.from(tabsEl.children).forEach((c, j) => {
    c.classList.toggle("active", i === j);
  });
  contentEl.textContent = currentFiles[i].contents;
}

async function downloadZip() {
  if (currentFiles.length === 0) return;
  // JSZip is loaded as a global from CDN <script>.
  const zip = new JSZip();
  const root = zip.folder(currentManifestName);
  for (const f of currentFiles) {
    root.file(f.path, f.contents);
  }
  const blob = await zip.generateAsync({ type: "blob" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${currentManifestName}.zip`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// Run a quick validate so the UI shows status on load.
validate();
