import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function platformIcon(platform: string): string {
  const map: Record<string, string> = {
    youtube: "🎬",
    twitter: "🐦",
    instagram: "📸",
    tiktok: "🎵",
    facebook: "👤",
    reddit: "🤖",
    twitch: "🎮",
    vimeo: "🎥",
    soundcloud: "🎧",
    bittorrent: "🧲",
    torrent: "🧲",
    magnet: "🧲",
  };
  return map[platform.toLowerCase()] ?? "🌐";
}

export function platformColor(platform: string): string {
  const map: Record<string, string> = {
    youtube: "text-red-500",
    twitter: "text-sky-400",
    instagram: "text-pink-500",
    tiktok: "text-primary",
    facebook: "text-blue-500",
    reddit: "text-orange-500",
    twitch: "text-primary",
    vimeo: "text-cyan-400",
    soundcloud: "text-orange-400",
    bittorrent: "text-teal-400",
    torrent: "text-teal-400",
    magnet: "text-teal-400",
  };
  return map[platform.toLowerCase()] ?? "text-zinc-400";
}

export function relativeTime(timestamp: number): string {
  const now = Date.now() / 1000;
  const diff = now - timestamp;
  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  return `${Math.floor(diff / 86400)}d ago`;
}

export function optimizeThumbnailUrl(url: string): string {
  if (!url) return url;
  // Use 320x180 mqdefault for YouTube card thumbnails instead of 1280x720 (~16x less decoded RAM)
  return url.replace(
    /^(https?:\/\/i\d*\.ytimg\.com\/vi)(?:_webp)?(\/[^/?#]+\/)(?:maxresdefault|sddefault|hqdefault|hq720)\.(?:jpg|webp)(.*)$/i,
    "$1$2mqdefault.jpg$3"
  );
}
