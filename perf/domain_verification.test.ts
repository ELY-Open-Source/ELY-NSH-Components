import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1094 DomainVerification: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1094" } });
  await measure(app, "1094 DomainVerification mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1094 DOMAINVERIFICATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
