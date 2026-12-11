import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1941 EncryptionBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1941" } });
  await measure(app, "1941 EncryptionBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1941 ENCRYPTIONBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
