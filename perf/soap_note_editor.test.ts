import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0859 SoapNoteEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0859" } });
  await measure(app, "0859 SoapNoteEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0859 SOAPNOTEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
