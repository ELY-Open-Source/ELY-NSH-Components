import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1553 PrivacyMask: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1553" } });
  await measure(app, "1553 PrivacyMask mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1553 PRIVACYMASK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
