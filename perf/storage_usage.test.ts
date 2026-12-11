import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1438 StorageUsage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1438" } });
  await measure(app, "1438 StorageUsage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1438 STORAGEUSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
