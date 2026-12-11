import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0870 TriageForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0870" } });
  await measure(app, "0870 TriageForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0870 TRIAGEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
