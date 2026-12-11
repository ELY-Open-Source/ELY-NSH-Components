import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2402 LeakDetection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2402" } });
  await measure(app, "2402 LeakDetection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2402 LEAKDETECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
