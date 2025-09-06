import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  async rewrites() {
    // Only add in development mode
    if (process.env.NODE_ENV === "development" && process.env.BACKEND_URL) {
      return [
        {
          source: "/api/:path*",
          destination: `${process.env.BACKEND_URL}/api/:path*`,
        },
      ];
    }
    return [];
  },
};

export default nextConfig;
