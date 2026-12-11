import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1246 StorageBucketBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1246" } });
  await measure(app, "1246 StorageBucketBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1246 STORAGEBUCKETBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
