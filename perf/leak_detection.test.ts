import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2402 LeakDetection: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2402" } });
  await measure(app, "2402 LeakDetection theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
