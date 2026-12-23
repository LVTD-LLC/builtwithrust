(() => {
  const list = document.getElementById("liked-projects");
  const nav = document.getElementById("liked-nav");
  const collection = document.getElementById("collection");
  const order = document.getElementById("liked-sort");

  function sortRows() {
    const rows = [...list.children];
    rows.sort((a, b) => {
      if (order.value === "name") return a.dataset.name.localeCompare(b.dataset.name);
      if (order.value === "stars") return b.dataset.stars - a.dataset.stars;
      return a.dataset.rank - b.dataset.rank;
    });
    list.replaceChildren(...rows);
  }
  order?.addEventListener("change", sortRows);

  const prefix = "bwr:like:";
  const status = document.createElement("div");
  status.id = "like-status";
  status.setAttribute("role", "status");
  document.body.append(status);
  let timer;
  function notify(message) {
    status.textContent = message;
    clearTimeout(timer);
    timer = setTimeout(() => { status.textContent = ""; }, 4000);
  }

  const saved = value => Boolean(value && !value.startsWith("?"));
  function render(button, liked, count) {
    button.setAttribute("aria-pressed", String(liked));
    button.title = liked ? "Remove from Liked" : "Like and save in this browser";
    if (count !== undefined) button.querySelector("span").textContent = count;
    button.disabled = false;
  }

  let loadId = 0;
  async function refresh() {
    const id = ++loadId;
    try {
      const keys = Object.keys(localStorage)
        .filter(k => k.startsWith(prefix) && saved(localStorage.getItem(k)));
      nav.hidden = !keys.length;
      if (list) {
        if (!keys.length) return location.replace("/");
        const slugs = keys.sort((a,b) => localStorage.getItem(b).localeCompare(localStorage.getItem(a)))
          .map(k => k.slice(prefix.length));
        const res = await fetch("/api/liked", {
          method: "POST", headers: {"Content-Type": "application/json"}, body: JSON.stringify(slugs)
        });
        if (!res.ok) throw Error();
        const html = await res.text();
        if (id !== loadId) return;
        list.innerHTML = html;
        list.querySelectorAll("img").forEach(img => {
          img.onerror = () => {
            const initial = document.createElement("span");
            initial.className = "logo saved-initial";
            initial.setAttribute("aria-hidden", "true");
            initial.textContent = Array.from(img.closest("li").dataset.name)[0];
            img.replaceWith(initial);
          };
        });
        const count = list.childElementCount;
        if (!count) return location.replace("/");
        document.getElementById("liked-count").textContent = count;
        order.hidden = count < 2;
        sortRows();
        collection.hidden = false;
        document.getElementById("liked-loading").hidden = true;
      }
      document.querySelectorAll("[data-like]").forEach(button => {
        render(button, saved(localStorage.getItem(prefix + button.dataset.like)));
      });
    } catch {
      if (id !== loadId || !list) return;
      const loading = document.getElementById("liked-loading");
      loading.hidden = false;
      loading.textContent = "Could not load likes. Check site storage and reload.";
    }
  }

  async function toggle(button, key, liked) {
    const value = localStorage.getItem(key);
    if (saved(value) === liked) return refresh();
    // Reserve the same anonymous key for retries, even if a response is lost.
    const token = value ? value.slice(-32) : crypto.randomUUID().replaceAll("-", "");
    if (liked) localStorage.setItem(key, "?" + token);
    const res = await fetch("/api/projects/" + encodeURIComponent(button.dataset.like) + "/like", {
      method: "PUT", headers: {"Content-Type": "application/json"}, body: JSON.stringify({token, liked})
    });
    if (!res.ok) throw Error(String(res.status));
    const total = await res.json();
    if (liked) localStorage.setItem(key, Date.now() + ":" + token);
    else localStorage.removeItem(key);
    render(button, liked, total);
    notify(liked ? "Saved to Liked in this browser" : "Removed from Liked");
    await refresh();
  }

  document.addEventListener("click", async event => {
    const button = event.target.closest("[data-like]");
    if (!button || button.disabled) return;
    button.disabled = true;
    const liked = button.getAttribute("aria-pressed") !== "true";
    const key = prefix + button.dataset.like;
    const run = () => toggle(button, key, liked);
    try {
      await (navigator.locks ? navigator.locks.request(key, run) : run());
    } catch (error) {
      notify(error.message === "429" ? "Too many changes. Try again later." : "Could not update like. Please retry.");
    } finally {
      button.disabled = false;
    }
  });
  window.addEventListener("storage", e => {
    if (!e.key || e.key.startsWith(prefix)) refresh();
  });
  window.addEventListener("pageshow", e => { if (e.persisted) refresh(); });
  refresh();
})();
