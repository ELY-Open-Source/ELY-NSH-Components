import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1854 ReadReceipts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1854" } });
  await measure(app, "1854 ReadReceipts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1854 READRECEIPTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
