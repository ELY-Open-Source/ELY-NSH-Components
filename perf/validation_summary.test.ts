import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0126 ValidationSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0126" } });
  await measure(app, "0126 ValidationSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0126 VALIDATIONSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
