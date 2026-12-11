import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2563 BackgroundJobs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2563" } });
  await measure(app, "2563 BackgroundJobs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2563 BACKGROUNDJOBS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
