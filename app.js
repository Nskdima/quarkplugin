const grid = document.getElementById("grid");
const searchInput = document.getElementById("search");
const countEl = document.getElementById("count");

let allPlugins = [];

function permBadges(perms = {}) {
  const labels = {
    buffer_read: "buffer:read",
    buffer_write: "buffer:write",
    register_commands: "commands",
    ui_status_bar: "status-bar",
    ui_tree_view: "tree-view",
    provide_lsp: "lsp",
  };
  return Object.entries(labels)
    .filter(([k]) => perms[k])
    .map(([, label]) => `<span class="badge">${label}</span>`)
    .join("");
}

function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function render(query = "") {
  const q = query.trim().toLowerCase();
  const filtered = allPlugins.filter((p) => {
    if (!q) return true;
    const hay = [
      p.id,
      p.name,
      p.author,
      p.description,
      ...(p.languages || []),
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });

  countEl.textContent = `${filtered.length} плаг.`;

  if (filtered.length === 0) {
    grid.innerHTML = `<div class="meta">Ничего не найдено.</div>`;
    return;
  }

  grid.innerHTML = filtered
    .map(
      (p) => `
      <article class="card">
        <div class="card-head">
          <h3>${escapeHtml(p.name)}</h3>
          <span class="version">v${escapeHtml(p.version)}</span>
        </div>
        <div class="meta">${escapeHtml(p.id)} · ${escapeHtml(p.author)}</div>
        <p class="desc">${escapeHtml(p.description)}</p>
        <div class="badges">${permBadges(p.permissions)}</div>
        <div class="sha" title="SHA-256: ${escapeHtml(p.sha256)}">sha256: ${escapeHtml(p.sha256)}</div>
        <div class="card-actions">
          <a class="btn btn-primary" href="${escapeHtml(p.download_url)}">Скачать .qkcode</a>
          <a class="btn" href="${escapeHtml(p.repository)}" target="_blank" rel="noopener">Репо</a>
          <button class="btn copy-btn" data-sha="${escapeHtml(p.sha256)}">SHA</button>
        </div>
      </article>`
    )
    .join("");

  grid.querySelectorAll(".copy-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(btn.dataset.sha);
        const orig = btn.textContent;
        btn.textContent = "OK";
        setTimeout(() => (btn.textContent = orig), 1200);
      } catch {
        btn.textContent = "Err";
      }
    });
  });
}

async function init() {
  try {
    const res = await fetch("index.json");
    const data = await res.json();
    allPlugins = data.plugins || [];
    render();
  } catch (err) {
    grid.innerHTML = `<div class="meta">Не удалось загрузить index.json: ${escapeHtml(err)}</div>`;
  }
}

searchInput.addEventListener("input", () => render(searchInput.value));
init();
