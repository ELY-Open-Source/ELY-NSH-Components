import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2230 WorkInstruction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2230" } });
  await measure(app, "2230 WorkInstruction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2230 WORKINSTRUCTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
