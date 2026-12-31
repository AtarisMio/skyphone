import type { AiChoice, ModelCatalog } from "./types";

export function modelSize(bytes: number) {
  return `${(bytes / 1e9).toFixed(2)} GB`;
}

export function downloadPercent(progress: ModelCatalog["download"]) {
  if (!progress || (progress.stage !== "runtime" && progress.stage !== "weights") || !progress.total) return null;
  return Math.min(100, Math.floor(100 * progress.bytes / progress.total));
}

export function modelAction(
  catalog: ModelCatalog,
  model: ModelCatalog["models"][number],
  selected?: AiChoice,
) {
  if (catalog.download?.id === model.id) return "cancel";
  if (!model.installed) return "download";
  if (!catalog.runtime_ready) return "prepare";
  if (selected?.provider === "omlx" && selected.model === model.id) return "active";
  return "use";
}
