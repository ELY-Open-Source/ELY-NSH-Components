import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0143 EditableTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0143" } });
  await measure(app, "0143 EditableTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0143 EDITABLETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
