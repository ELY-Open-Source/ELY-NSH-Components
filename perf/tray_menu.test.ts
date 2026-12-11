import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0290 TrayMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0290" } });
  await measure(app, "0290 TrayMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0290 TRAYMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
