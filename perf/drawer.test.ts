import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0183 Drawer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0183" } });
  await measure(app, "0183 Drawer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
