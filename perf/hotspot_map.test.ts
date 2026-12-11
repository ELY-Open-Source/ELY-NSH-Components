import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2504 HotspotMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2504" } });
  await measure(app, "2504 HotspotMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2504 HOTSPOTMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
