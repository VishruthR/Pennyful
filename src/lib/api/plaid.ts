import type { Account } from "$lib/types/account";
import type { AccountsGetResponse } from "$lib/types/accounts_get_response";
import type { LinkedInstitution } from "$lib/types/linked_institution";
import type { PlaidAccount } from "$lib/types/plaid_account";
import type { PlaidItem } from "$lib/types/plaid_item";
import { invoke } from "@tauri-apps/api/core";

const savePlaidCredentials = async (
  client_id: string,
  secret: string,
): Promise<string> => {
  return (await invoke("save_plaid_credentials", {
    clientId: client_id,
    secret: secret,
  })) as string;
};

const getPlaidItems = async (): Promise<PlaidItem[]> => {
  return await invoke("get_plaid_items");
};

const savePlaidClientId = async (client_id: string): Promise<void> => {
  await invoke("save_plaid_client_id", {
    clientId: client_id,
  });
};

const savePlaidSecret = async (secret: string): Promise<void> => {
  await invoke("save_plaid_secret", {
    secret: secret,
  });
};

const generateLinkToken = async (): Promise<string> => {
  return (await invoke("generate_link_token")) as string;
};

const generateAccessTokenFromHostedLink = async (): Promise<string> => {
  return (await invoke("generate_access_token_from_hosted_link")) as string;
};

const getAccountsOfItem = async (item_id: string): Promise<Account[]> => {
  return (await invoke("get_accounts_of_item", {
    itemId: item_id,
  })) as Account[];
};

const getLinkedInstitutions = async (): Promise<LinkedInstitution[]> => {
  return (await invoke("get_linked_institutions")) as LinkedInstitution[];
};

const getAccountsOfItemFromPlaid = async (
  item_id: string,
): Promise<AccountsGetResponse> => {
  return (await invoke("get_accounts_of_item_from_plaid", {
    itemId: item_id,
  })) as AccountsGetResponse;
};

const addNewPlaidAccounts = async (
  accounts: PlaidAccount[],
  item_id: string,
): Promise<number> => {
  return await invoke("add_new_plaid_accounts", {
    newAccounts: accounts,
    itemId: item_id,
  });
};

const syncTransactions = async (item_id: string): Promise<number> => {
  return (await invoke("sync_transactions", {
    itemId: item_id,
    daysRequested: 30,
  })) as number;
};

export const plaidApi = {
  getPlaidItems,
  savePlaidCredentials,
  savePlaidClientId,
  savePlaidSecret,
  generateLinkToken,
  generateAccessTokenFromHostedLink,
  syncTransactions,
  getAccountsOfItem,
  getAccountsOfItemFromPlaid,
  getLinkedInstitutions,
  addNewPlaidAccounts,
};
