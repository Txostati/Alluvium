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
} from "@/lib/tauri";
import { cancelJob } from "@/lib/tauri";

interface QueueStore {
  jobs: Record<string, DownloadJob>;
  initialized: boolean;
  initListeners: () => Promise<() => void>;
  syncFromBackend: () => Promise<void>;
  updateProgress: (event: DownloadProgressEvent) => void;
  completeJob: (event: DownloadCompleteEvent) => void;
  failJob: (event: DownloadErrorEvent) => void;
  addJob: (job: DownloadJob) => void;
  cancelJobAction: (id: string) => Promise<void>;
  removeJob: (id: string) => void;
  activeCount: () => number;
}

export const useQueueStore = create<QueueStore>()(
  subscribeWithSelector((set, get) => ({
    jobs: {},
    initialized: false,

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

    removeJob: (id) =>
      set((state) => {
        const { [id]: _, ...rest } = state.jobs;
        return { jobs: rest };
      }),

    activeCount: () => {
      const jobs = get().jobs;
      return Object.values(jobs).filter(
        (j) => j.status === "downloading" || j.status === "queued" || j.status === "postProcessing"
      ).length;
    },
  }))
);
