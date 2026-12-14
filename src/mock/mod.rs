//! Mock data provider for development and testing

mod data;

pub use data::*;

use crate::api::models::*;

/// Mock client that provides fake data
pub struct MockClient {
    data: MockData,
}

impl MockClient {
    pub fn new() -> Self {
        Self {
            data: MockData::generate(),
        }
    }

    pub fn clients(&self) -> MockClientsEndpoint<'_> {
        MockClientsEndpoint { data: &self.data }
    }

    pub fn portfolios(&self) -> MockPortfoliosEndpoint<'_> {
        MockPortfoliosEndpoint { data: &self.data }
    }

    pub fn insurance(&self) -> MockInsuranceEndpoint<'_> {
        MockInsuranceEndpoint { data: &self.data }
    }

    pub fn superannuation(&self) -> MockSuperannuationEndpoint<'_> {
        MockSuperannuationEndpoint { data: &self.data }
    }

    pub fn risk_profiles(&self) -> MockRiskProfilesEndpoint<'_> {
        MockRiskProfilesEndpoint { data: &self.data }
    }

    pub fn documents(&self) -> MockDocumentsEndpoint<'_> {
        MockDocumentsEndpoint { data: &self.data }
    }
}

impl Default for MockClient {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock clients endpoint
pub struct MockClientsEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockClientsEndpoint<'a> {
    pub fn list(&self) -> Vec<ClientSummary> {
        self.data.clients.iter().map(|c| c.clone().into()).collect()
    }

    pub fn get(&self, id: &str) -> Option<Client> {
        self.data.clients.iter().find(|c| c.id == id).cloned()
    }

    pub fn search(&self, filter: &ClientFilter) -> Vec<ClientSummary> {
        self.data
            .clients
            .iter()
            .filter(|c| {
                if let Some(query) = &filter.query {
                    let query_lower = query.to_lowercase();
                    let name_match = c.entity_name.to_lowercase().contains(&query_lower);
                    let email_match = c
                        .contact
                        .email
                        .as_ref()
                        .map(|e| e.to_lowercase().contains(&query_lower))
                        .unwrap_or(false);
                    if !name_match && !email_match {
                        return false;
                    }
                }
                if let Some(status) = &filter.status {
                    if &c.status != status {
                        return false;
                    }
                }
                if let Some(adviser_id) = &filter.adviser_id {
                    if c.adviser_id.as_ref() != Some(adviser_id) {
                        return false;
                    }
                }
                true
            })
            .map(|c| c.clone().into())
            .collect()
    }
}

/// Mock portfolios endpoint
pub struct MockPortfoliosEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockPortfoliosEndpoint<'a> {
    pub fn list_for_client(&self, client_id: &str) -> Vec<PortfolioSummary> {
        self.data
            .portfolios
            .iter()
            .filter(|p| p.client_id == client_id)
            .map(|p| p.clone().into())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Portfolio> {
        self.data.portfolios.iter().find(|p| p.id == id).cloned()
    }

    pub fn holdings(&self, id: &str) -> Vec<Holding> {
        self.data
            .portfolios
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.holdings.clone())
            .unwrap_or_default()
    }

    pub fn transactions(&self, id: &str) -> Vec<Transaction> {
        self.data
            .transactions
            .iter()
            .filter(|t| t.portfolio_id == id)
            .cloned()
            .collect()
    }

    pub fn performance(&self, id: &str) -> Option<PortfolioPerformance> {
        self.data
            .portfolios
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.performance.clone())
    }
}

/// Mock insurance endpoint
pub struct MockInsuranceEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockInsuranceEndpoint<'a> {
    pub fn list_for_client(&self, client_id: &str) -> Vec<InsurancePolicySummary> {
        self.data
            .insurance_policies
            .iter()
            .filter(|p| p.client_id == client_id)
            .map(|p| p.clone().into())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<InsurancePolicy> {
        self.data
            .insurance_policies
            .iter()
            .find(|p| p.id == id)
            .cloned()
    }

    pub fn list_by_type(&self, policy_type: InsurancePolicyType) -> Vec<InsurancePolicySummary> {
        self.data
            .insurance_policies
            .iter()
            .filter(|p| p.policy_type == policy_type)
            .map(|p| p.clone().into())
            .collect()
    }

    pub fn coverage(&self, client_id: &str) -> InsuranceCoverage {
        let policies: Vec<InsurancePolicySummary> = self.list_for_client(client_id);

        let total_life = policies
            .iter()
            .filter(|p| p.policy_type == InsurancePolicyType::Life)
            .map(|p| p.sum_insured.amount)
            .sum();

        let total_tpd = policies
            .iter()
            .filter(|p| p.policy_type == InsurancePolicyType::Tpd)
            .map(|p| p.sum_insured.amount)
            .sum();

        let total_income = policies
            .iter()
            .filter(|p| p.policy_type == InsurancePolicyType::Income)
            .map(|p| p.sum_insured.amount)
            .sum();

        let total_trauma = policies
            .iter()
            .filter(|p| p.policy_type == InsurancePolicyType::Trauma)
            .map(|p| p.sum_insured.amount)
            .sum();

        let total_premium = policies.iter().map(|p| p.premium.amount).sum();

        InsuranceCoverage {
            client_id: client_id.to_string(),
            total_life_cover: Money::new(total_life),
            total_tpd_cover: Money::new(total_tpd),
            total_income_cover: Money::new(total_income),
            total_trauma_cover: Money::new(total_trauma),
            total_annual_premium: Money::new(total_premium),
            policies,
        }
    }
}

/// Mock superannuation endpoint
pub struct MockSuperannuationEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockSuperannuationEndpoint<'a> {
    pub fn list_for_client(&self, client_id: &str) -> Vec<SuperannuationSummary> {
        self.data
            .super_funds
            .iter()
            .filter(|f| f.client_id == client_id)
            .map(|f| f.clone().into())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<SuperannuationFund> {
        self.data.super_funds.iter().find(|f| f.id == id).cloned()
    }

    pub fn contributions(&self, fund_id: &str) -> Vec<Contribution> {
        self.data
            .contributions
            .iter()
            .filter(|c| c.fund_id == fund_id)
            .cloned()
            .collect()
    }

    pub fn contribution_caps(&self, _client_id: &str) -> ContributionCaps {
        // Return standard caps for FY2024
        ContributionCaps {
            financial_year: "2024".to_string(),
            concessional_cap: Money::new(27500.0),
            non_concessional_cap: Money::new(110000.0),
            concessional_used: Money::new(15000.0),
            non_concessional_used: Money::new(0.0),
            concessional_remaining: Money::new(12500.0),
            non_concessional_remaining: Money::new(110000.0),
            bring_forward_available: true,
            bring_forward_amount: Some(Money::new(330000.0)),
        }
    }

    pub fn investment_options(&self, fund_id: &str) -> Vec<InvestmentOption> {
        self.data
            .super_funds
            .iter()
            .find(|f| f.id == fund_id)
            .map(|f| f.investment_options.clone())
            .unwrap_or_default()
    }
}

/// Mock risk profiles endpoint
pub struct MockRiskProfilesEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockRiskProfilesEndpoint<'a> {
    pub fn get(&self, client_id: &str) -> Option<RiskProfile> {
        self.data
            .risk_profiles
            .iter()
            .find(|r| r.client_id == client_id)
            .cloned()
    }
}

/// Mock documents endpoint
pub struct MockDocumentsEndpoint<'a> {
    data: &'a MockData,
}

impl<'a> MockDocumentsEndpoint<'a> {
    pub fn list(&self, filter: &DocumentFilter) -> Vec<DocumentSummary> {
        self.data
            .documents
            .iter()
            .filter(|d| {
                if let Some(client_id) = &filter.client_id {
                    if &d.client_id != client_id {
                        return false;
                    }
                }
                if let Some(doc_type) = &filter.document_type {
                    if &d.document_type != doc_type {
                        return false;
                    }
                }
                true
            })
            .map(|d| d.clone().into())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Document> {
        self.data.documents.iter().find(|d| d.id == id).cloned()
    }
}
