(() => {
  const list = document.getElementById("liked-projects");
  if (!list && !document.querySelector("[data-like]")) return;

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
      if (list) {
        const slugs = Object.keys(localStorage)
          .filter(k => k.startsWith(prefix) && saved(localStorage.getItem(k)))
          .sort((a,b) => localStorage.getItem(b).localeCompare(localStorage.getItem(a)))
          .map(k => k.slice(prefix.length));
        if (!slugs.length) {
          list.textContent = "No likes yet. Tap the heart on a project to save it here.";
          return;
        }
        const res = await fetch("/api/liked", {
          method: "POST", headers: {"Content-Type": "application/json"}, body: JSON.stringify(slugs)
        });
        if (!res.ok) throw Error();
        const html = await res.text();
        if (id !== loadId) return;
        list.innerHTML = html;
      }
      document.querySelectorAll("[data-like]").forEach(button => {
        render(button, saved(localStorage.getItem(prefix + button.dataset.like)));
      });
    } catch {
      if (list) list.textContent = "Could not load likes. Check site storage and reload.";
      else notify("Enable site storage to save likes.");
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
    if (list) await refresh();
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
