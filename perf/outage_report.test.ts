import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2387 OutageReport: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2387" } });
  await measure(app, "2387 OutageReport theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
