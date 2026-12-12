import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2563 BackgroundJobs: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2563" } });
  await measure(app, "2563 BackgroundJobs theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
