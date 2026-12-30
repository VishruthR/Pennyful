<script lang="ts">
  import MonthByMonthSpendingChart from "$lib/components/MonthByMonthSpendingChart.svelte";
  import TransactionsTable from "$lib/components/TransactionsTable.svelte";
  import TopCategories from "$lib/components/TopCategories.svelte";
  import type { PageProps } from "./$types";
  import { invalidate } from "$app/navigation";
  import Button from "$lib/components/Button.svelte";
  import { plaidApi } from "$lib/api/plaid";
  import { runAsync } from "$lib/utils/runAsync.svelte";

  let { data }: PageProps = $props();

  const handleTransactionsLoad = async () => {
    await invalidate("home:transactions-table");
  };

  let syncTransactions = runAsync(async () => {
    const plaidItems = await plaidApi.getPlaidItems();
    await Promise.all(
      plaidItems.map(async (item) => {
        const count = await plaidApi.syncTransactions(item.item_id);
        console.log("transactions synced", count);
      }),
    );

    await invalidate("home:transaction-table");
  });
</script>

<main class="container">
  <div class="header-row">
    <Button
      onclick={() => syncTransactions.run()}
      loading={syncTransactions.loading()}
      loadingText="Loading...">Sync Transaction</Button
    >
  </div>
  <div class="body">
    <MonthByMonthSpendingChart monthlyStats={data.monthlyStats} />
    <TopCategories categories={data.categories} />
  </div>
  <TransactionsTable onTransactionsLoad={handleTransactionsLoad} />
</main>

<style>
  .container {
    min-height: 100vh;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 16px 32px;
    gap: 16px;
  }

  .header-row {
    display: flex;
    width: 100%;
    justify-content: flex-end;
    align-items: center;
  }

  .body {
    display: flex;
    width: 100%;
    gap: 25px;
  }
</style>
