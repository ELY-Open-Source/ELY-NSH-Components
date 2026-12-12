import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0287 DockLayout: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0287" } });
  await measure(app, "0287 DockLayout theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
