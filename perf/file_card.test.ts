import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0248 FileCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0248" } });
  await measure(app, "0248 FileCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0248 FILECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
