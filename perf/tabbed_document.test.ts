import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0288 TabbedDocument: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0288" } });
  await measure(app, "0288 TabbedDocument mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0288 TABBEDDOCUMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
