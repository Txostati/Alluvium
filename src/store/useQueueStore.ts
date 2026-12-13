import { create } from "zustand";
import { subscribeWithSelector } from "zustand/middleware";
import type {
  DownloadJob,
  DownloadProgressEvent,
  DownloadCompleteEvent,
  DownloadErrorEvent,
} from "@/types/download";
import {
  onDownloadProgress,
  onDownloadComplete,
  onDownloadError,
  getQueue,
  cancelJob,
  removeJob as removeJobBackend,
  clearCompletedJobs as clearCompletedJobsBackend,
} from "@/lib/tauri";

export type DownloadCategory = "all" | "video" | "audio" | "torrent";

export interface CategoryCountMap {
  all: number;
  video: number;
  audio: number;
  torrent: number;
}

interface QueueStore {
  jobs: Record<string, DownloadJob>;
  initialized: boolean;
  categoryFilter: DownloadCategory;
  setCategoryFilter: (category: DownloadCategory) => void;
  historyCategoryFilter: DownloadCategory;
  setHistoryCategoryFilter: (category: DownloadCategory) => void;
  historyCategoryCounts: CategoryCountMap;
  setHistoryCategoryCounts: (counts: CategoryCountMap) => void;
  initListeners: () => Promise<() => void>;
  syncFromBackend: () => Promise<void>;
  updateProgress: (event: DownloadProgressEvent) => void;
  completeJob: (event: DownloadCompleteEvent) => void;
  failJob: (event: DownloadErrorEvent) => void;
  addJob: (job: DownloadJob) => void;
  cancelJobAction: (id: string) => Promise<void>;
  removeJob: (id: string) => void;
  clearCompletedJobs: () => void;
  activeCount: () => number;
}

export const useQueueStore = create<QueueStore>()(
  subscribeWithSelector((set, get) => ({
    jobs: {},
    initialized: false,
    categoryFilter: "all",
    historyCategoryFilter: "all",
    historyCategoryCounts: { all: 0, video: 0, audio: 0, torrent: 0 },

    setCategoryFilter: (categoryFilter) => set({ categoryFilter }),
    setHistoryCategoryFilter: (historyCategoryFilter) => set({ historyCategoryFilter }),
    setHistoryCategoryCounts: (historyCategoryCounts) => set({ historyCategoryCounts }),

    initListeners: async () => {
      const unlisteners = await Promise.all([
        onDownloadProgress((ev) => get().updateProgress(ev)),
        onDownloadComplete((ev) => get().completeJob(ev)),
        onDownloadError((ev) => get().failJob(ev)),
      ]);
      // Sync existing jobs
      await get().syncFromBackend();
      set({ initialized: true });
      return () => unlisteners.forEach((fn) => fn());
    },

    syncFromBackend: async () => {
      try {
        const jobs = await getQueue();
        const map: Record<string, DownloadJob> = {};
        jobs.forEach((j) => (map[j.id] = j));
        set({ jobs: map });
      } catch { /* backend not ready yet */ }
    },

    updateProgress: (event) =>
      set((state) => {
        const job = state.jobs[event.id];
        if (!job) return state;
        if (job.status === "cancelled" || job.status === "complete" || job.status === "failed") {
          return state;
        }
        return {
          jobs: {
            ...state.jobs,
            [event.id]: {
              ...job,
              progress: event.percent,
              speed: event.speed,
              eta: event.eta,
              fileSize: event.fileSize,
              status: "downloading",
            },
          },
        };
      }),

    completeJob: (event) =>
      set((state) => {
        const job = state.jobs[event.id];
        if (!job) return state;
        return {
          jobs: {
            ...state.jobs,
            [event.id]: {
              ...job,
              status: "complete",
              progress: 100,
              outputPath: event.outputPath,
              completedAt: Date.now() / 1000,
            },
          },
        };
      }),

    failJob: (event) =>
      set((state) => {
        const job = state.jobs[event.id];
        if (!job) return state;
        return {
          jobs: {
            ...state.jobs,
            [event.id]: {
              ...job,
              status: "failed",
              error: event.message,
            },
          },
        };
      }),

    addJob: (job) =>
      set((state) => ({
        jobs: { ...state.jobs, [job.id]: job },
      })),

    cancelJobAction: async (id) => {
      // Optimistically mark cancelled immediately so UI updates instantly
      set((state) => {
        const job = state.jobs[id];
        if (!job) return state;
        return {
          jobs: {
            ...state.jobs,
            [id]: { ...job, status: "cancelled", speed: undefined, eta: undefined },
          },
        };
      });
      try {
        await cancelJob(id);
      } catch (e) {
        console.error("Failed to cancel job", e);
      }
    },

    removeJob: (id) => {
      set((state) => {
        const { [id]: _, ...rest } = state.jobs;
        return { jobs: rest };
      });
      void removeJobBackend(id).catch(() => {});
    },

    clearCompletedJobs: () => {
      set((state) => {
        const remaining: Record<string, DownloadJob> = {};
        for (const [id, job] of Object.entries(state.jobs)) {
          if (!["complete", "failed", "cancelled"].includes(job.status)) {
            remaining[id] = job;
          }
        }
        return { jobs: remaining };
      });
      void clearCompletedJobsBackend().catch(() => {});
    },

    activeCount: () => {
      const jobs = get().jobs;
      return Object.values(jobs).filter(
        (j) => j.status === "downloading" || j.status === "queued" || j.status === "postProcessing"
      ).length;
    },
  }))
);
