import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0263 SlashMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0263" } });
  await measure(app, "0263 SlashMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0263 SLASHMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
