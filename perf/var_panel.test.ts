import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0438 VarPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0438" } });
  await measure(app, "0438 VarPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
