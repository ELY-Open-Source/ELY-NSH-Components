import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0072 MonoReadout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0072" } });
  await measure(app, "0072 MonoReadout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0072 MONOREADOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
