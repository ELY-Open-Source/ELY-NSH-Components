import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0182 AlertDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0182" } });
  await measure(app, "0182 AlertDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0182 ALERTDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
