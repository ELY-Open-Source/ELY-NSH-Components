import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1259 SearchPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1259" } });
  await measure(app, "1259 SearchPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1259 SEARCHPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
