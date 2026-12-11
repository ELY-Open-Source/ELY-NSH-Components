import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0904 DispenseVerify: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0904" } });
  await measure(app, "0904 DispenseVerify mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0904 DISPENSEVERIFY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
