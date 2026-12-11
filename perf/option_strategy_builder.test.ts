import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0384 OptionStrategyBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0384" } });
  await measure(app, "0384 OptionStrategyBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0384 OPTIONSTRATEGYBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
