import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2547 ToolCallCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2547" } });
  await measure(app, "2547 ToolCallCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2547 TOOLCALLCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
