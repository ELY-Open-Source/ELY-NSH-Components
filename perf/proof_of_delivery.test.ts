import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0710 ProofOfDelivery: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0710" } });
  await measure(app, "0710 ProofOfDelivery theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
