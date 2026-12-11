import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0821 VisitSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0821" } });
  await measure(app, "0821 VisitSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0821 VISITSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
