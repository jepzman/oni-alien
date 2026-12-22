// The finished page goes to rust/target/book3-ch13-dist, out of the repository, with plain file names (no
// content hashes) so the book's listing of it is the same on every build.
import { defineConfig } from "vite";

export default defineConfig({
  build: {
    outDir: "../../../target/book3-ch13-dist",
    emptyOutDir: true,
    target: "es2022",
    rollupOptions: { output: { entryFileNames: "assets/[name].js", assetFileNames: "assets/[name][extname]" } },
  },
});
