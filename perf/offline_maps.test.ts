import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1652 OfflineMaps: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1652" } });
  await measure(app, "1652 OfflineMaps mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1652 OFFLINEMAPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
