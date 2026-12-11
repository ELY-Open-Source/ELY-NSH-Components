import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0948 CertificateCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0948" } });
  await measure(app, "0948 CertificateCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0948 CERTIFICATECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
