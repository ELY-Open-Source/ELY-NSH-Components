import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0290 TrayMenu: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0290" } });
  await measure(app, "0290 TrayMenu theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
