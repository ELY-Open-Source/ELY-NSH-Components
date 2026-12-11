import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2175 LootTableEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2175" } });
  await measure(app, "2175 LootTableEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2175 LOOTTABLEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
