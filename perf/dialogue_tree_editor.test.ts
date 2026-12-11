import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2173 DialogueTreeEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2173" } });
  await measure(app, "2173 DialogueTreeEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2173 DIALOGUETREEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
