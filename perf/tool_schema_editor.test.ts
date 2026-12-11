import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2566 ToolSchemaEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2566" } });
  await measure(app, "2566 ToolSchemaEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2566 TOOLSCHEMAEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
