import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0425 PeerComparisonTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0425" } });
  await measure(app, "0425 PeerComparisonTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0425 PEERCOMPARISONTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
