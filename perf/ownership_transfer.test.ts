import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1101 OwnershipTransfer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1101" } });
  await measure(app, "1101 OwnershipTransfer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1101 OWNERSHIPTRANSFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
