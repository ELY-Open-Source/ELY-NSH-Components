import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0573 AddressVerification: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0573" } });
  await measure(app, "0573 AddressVerification mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0573 ADDRESSVERIFICATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
