import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2180 ProfilerOverlay: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2180" } });
  await measure(app, "2180 ProfilerOverlay theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
