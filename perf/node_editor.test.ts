import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0266 NodeEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0266" } });
  await measure(app, "0266 NodeEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0266 NODEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
