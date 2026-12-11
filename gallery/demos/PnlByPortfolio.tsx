import { View } from "nsh";
import { PnlByPortfolio } from "ely/energy";
import { sample } from "../samples/energy";

/** 2373 PnlByPortfolio: profit and loss by portfolio: the total, realized and unrealized by portfolio in bars, and each portfolio's figures to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <PnlByPortfolio total={412000} portfolios={sample.portfolios} pnl={sample.portfolio_pnl} />
      <PnlByPortfolio total={-86000} portfolios={sample.portfolios} pnl={sample.portfolio_pnl} variant="grouped" />
    </View>
  );
}
