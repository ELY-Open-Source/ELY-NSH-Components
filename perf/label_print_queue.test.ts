import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0738 LabelPrintQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0738" } });
  await measure(app, "0738 LabelPrintQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0738 LABELPRINTQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
