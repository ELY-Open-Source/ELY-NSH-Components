import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1895 ProfileVisitors: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1895" } });
  await measure(app, "1895 ProfileVisitors mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1895 PROFILEVISITORS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
