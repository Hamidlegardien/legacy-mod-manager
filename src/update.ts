import { api, type UpdateInfo } from "./api";
import { errText, h, icon, toast, toastBox } from "./ui";

const KEY = "autoupdate";
export const autoCheck = () => localStorage.getItem(KEY) !== "off";
export const setAutoCheck = (on: boolean) => localStorage.setItem(KEY, on ? "on" : "off");

/** Carte persistante : l'utilisateur choisit d'installer ou de remettre à plus tard. */
function offer(info: UpdateInfo) {
  if (document.getElementById("update-offer")) return;
  const later = h("button", { class: "btn ghost small", onclick: () => card.remove() }, "Plus tard");
  const go = h(
    "button",
    {
      class: "btn primary small",
      onclick: async () => {
        go.disabled = later.disabled = true;
        go.textContent = "Téléchargement…";
        try {
          await api.installUpdate(); // l'appli se ferme et l'installeur prend le relais
        } catch (e) {
          toast("err", errText(e));
          go.disabled = later.disabled = false;
          go.textContent = "Mettre à jour";
        }
      },
    },
    "Mettre à jour",
  );
  const card = h(
    "div",
    { id: "update-offer", class: "toast info", role: "status" },
    icon("download", 20),
    h("span", { class: "toast-text" }, `Version ${info.version} disponible.`),
    later,
    go,
  );
  toastBox().append(card);
}

export async function checkOnStart() {
  if (!autoCheck()) return;
  try {
    const u = await api.checkUpdate();
    if (u) offer(u);
  } catch {
    // Hors ligne ou limite GitHub : pas de bruit au démarrage.
  }
}

export async function manualCheck() {
  try {
    const u = await api.checkUpdate();
    if (u) offer(u);
    else toast("ok", "Tu as déjà la dernière version.");
  } catch (e) {
    toast("err", errText(e));
  }
}
