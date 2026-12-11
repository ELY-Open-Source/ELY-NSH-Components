import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1219 SchemaExplorer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1219" } });
  await measure(app, "1219 SchemaExplorer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1219 SCHEMAEXPLORER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
