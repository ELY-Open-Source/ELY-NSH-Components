import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2606 ToolNode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2606" } });
  await measure(app, "2606 ToolNode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2606 TOOLNODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
