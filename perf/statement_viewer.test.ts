import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0486 StatementViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0486" } });
  await measure(app, "0486 StatementViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0486 STATEMENTVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
