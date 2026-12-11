import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0257 CodeEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0257" } });
  await measure(app, "0257 CodeEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0257 CODEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
