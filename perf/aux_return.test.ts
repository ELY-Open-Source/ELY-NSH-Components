import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1299 AuxReturn: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1299" } });
  await measure(app, "1299 AuxReturn mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1299 AUXRETURN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
