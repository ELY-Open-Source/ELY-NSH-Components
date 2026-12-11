import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0438 VarPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0438" } });
  await measure(app, "0438 VarPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0438 VARPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
