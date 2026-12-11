import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2183 ModBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2183" } });
  await measure(app, "2183 ModBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2183 MODBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
