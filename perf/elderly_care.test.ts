import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2516 ElderlyCare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2516" } });
  await measure(app, "2516 ElderlyCare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2516 ELDERLYCARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
