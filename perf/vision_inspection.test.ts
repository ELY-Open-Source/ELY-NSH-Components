import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2251 VisionInspection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2251" } });
  await measure(app, "2251 VisionInspection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2251 VISIONINSPECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
