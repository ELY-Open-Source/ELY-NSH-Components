import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0153 Kanban: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0153" } });
  await measure(app, "0153 Kanban mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0153 KANBAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
