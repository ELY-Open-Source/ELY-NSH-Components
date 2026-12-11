import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1186 CoverageReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1186" } });
  await measure(app, "1186 CoverageReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1186 COVERAGEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
