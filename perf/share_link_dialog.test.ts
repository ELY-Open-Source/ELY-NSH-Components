import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1470 ShareLinkDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1470" } });
  await measure(app, "1470 ShareLinkDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1470 SHARELINKDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
