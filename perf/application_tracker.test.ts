import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2418 ApplicationTracker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2418" } });
  await measure(app, "2418 ApplicationTracker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
