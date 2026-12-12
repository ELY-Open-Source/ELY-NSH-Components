import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0573 AddressVerification: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0573" } });
  await measure(app, "0573 AddressVerification theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
