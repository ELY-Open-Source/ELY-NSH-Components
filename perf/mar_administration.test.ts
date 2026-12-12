import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0902 MarAdministration: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0902" } });
  await measure(app, "0902 MarAdministration theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
