import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1908 ReportQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1908" } });
  await measure(app, "1908 ReportQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1908 REPORTQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
