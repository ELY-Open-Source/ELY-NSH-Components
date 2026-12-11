import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1821 OfflineRegion: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1821" } });
  await measure(app, "1821 OfflineRegion mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1821 OFFLINEREGION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
