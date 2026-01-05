use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use log::{info, warn};

/// AdiOS Zed IDE Plugin
/// 
/// Professional AI-enhanced code editor optimized for data engineering and ML workflows.
/// Implements a freemium commercial model with Community, Pro, and Enterprise tiers.
pub struct ZedIdePlugin {
    editor_state: RwLock<EditorState>,
    usage_metrics: RwLock<UsageMetrics>,
    feature_gates: HashMap<String, FeatureGate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureGate {
    pub required_tier: Option<String>,
    pub always_allowed: bool,
}

impl FeatureGate {
    pub fn always_allowed() -> Self {
        Self {
            required_tier: None,
            always_allowed: true,
        }
    }

    pub fn requires_tier(tier: &str) -> Self {
        Self {
            required_tier: Some(tier.to_string()),
            always_allowed: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorState {
    pub open_files: Vec<OpenFile>,
    pub active_projects: Vec<Project>,
    pub user_preferences: UserPreferences,
    pub collaboration_sessions: Vec<CollaborationSession>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenFile {
    pub id: Uuid,
    pub path: String,
    pub language: String,
    pub modified: bool,
    pub cursor_position: (usize, usize),
    pub last_accessed: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub path: String,
    pub project_type: ProjectType,
    pub git_repository: Option<String>,
    pub data_sources: Vec<DataSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectType {
    DataEngineering,
    DataScience,
    MLOps,
    Analytics,
    General,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub name: String,
    pub connection_string: String,
    pub schema_info: Option<SchemaInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaInfo {
    pub tables: Vec<TableInfo>,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
    pub row_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub theme: String,
    pub font_size: u32,
    pub tab_size: u32,
    pub auto_save: bool,
    pub ai_assistance_enabled: bool,
    pub telemetry_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationSession {
    pub id: Uuid,
    pub participants: Vec<String>,
    pub shared_files: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMetrics {
    pub session_start: DateTime<Utc>,
    pub files_opened: u32,
    pub lines_written: u32,
    pub ai_completions_used: u32,
    pub debug_sessions: u32,
    pub collaboration_minutes: u32,
    pub features_used: HashMap<String, u32>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            open_files: Vec::new(),
            active_projects: Vec::new(),
            user_preferences: UserPreferences {
                theme: "dark".to_string(),
                font_size: 14,
                tab_size: 4,
                auto_save: true,
                ai_assistance_enabled: false, // Requires Pro tier
                telemetry_enabled: true,
            },
            collaboration_sessions: Vec::new(),
        }
    }
}

impl Default for UsageMetrics {
    fn default() -> Self {
        Self {
            session_start: Utc::now(),
            files_opened: 0,
            lines_written: 0,
            ai_completions_used: 0,
            debug_sessions: 0,
            collaboration_minutes: 0,
            features_used: HashMap::new(),
        }
    }
}

impl ZedIdePlugin {
    pub fn new() -> Self {
        let mut feature_gates = HashMap::new();
        
        // Community tier features (always available)
        feature_gates.insert("basic_editing".to_string(), FeatureGate::always_allowed());
        feature_gates.insert("syntax_highlighting".to_string(), FeatureGate::always_allowed());
        feature_gates.insert("file_explorer".to_string(), FeatureGate::always_allowed());
        feature_gates.insert("git_basic".to_string(), FeatureGate::always_allowed());
        feature_gates.insert("plugin_system".to_string(), FeatureGate::always_allowed());
        feature_gates.insert("basic_themes".to_string(), FeatureGate::always_allowed());
        
        // Pro tier features
        feature_gates.insert("ai_completion".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("advanced_debugging".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("data_preview".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("notebook_integration".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("team_sync".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("advanced_git".to_string(), FeatureGate::requires_tier("pro"));
        feature_gates.insert("performance_profiling".to_string(), FeatureGate::requires_tier("pro"));
        
        // Enterprise tier features
        feature_gates.insert("enterprise_auth".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("audit_logging".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("custom_themes".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("priority_support".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("security_scanning".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("custom_extensions".to_string(), FeatureGate::requires_tier("enterprise"));
        feature_gates.insert("compliance_tools".to_string(), FeatureGate::requires_tier("enterprise"));

        Self {
            editor_state: RwLock::new(EditorState::default()),
            usage_metrics: RwLock::new(UsageMetrics::default()),
            feature_gates,
        }
    }

    /// Check if a feature is available for the current user
    pub async fn is_feature_available(&self, feature: &str) -> bool {
        if let Some(gate) = self.feature_gates.get(feature) {
            gate.always_allowed || gate.required_tier.as_ref().map_or(false, |tier| {
                // In a real implementation, this would check the user's license
                // For demo purposes, we'll assume community tier
                tier == "community"
            })
        } else {
            false
        }
    }

    /// Handle AI completion request (Pro tier feature)
    pub async fn handle_ai_completion(&self, request: CompletionRequest) -> Result<CompletionResponse, String> {
        if !self.is_feature_available("ai_completion").await {
            return Ok(CompletionResponse::upgrade_required("AI completion requires Pro tier"));
        }

        // Track usage
        {
            let mut metrics = self.usage_metrics.write().await;
            metrics.ai_completions_used += 1;
            *metrics.features_used.entry("ai_completion".to_string()).or_insert(0) += 1;
        }

        // Basic completion implementation
        Ok(CompletionResponse::basic_completion(request))
    }

    /// Generate usage report for billing and analytics
    pub async fn generate_usage_report(&self) -> UsageReport {
        let metrics = self.usage_metrics.read().await;
        let state = self.editor_state.read().await;

        UsageReport {
            plugin_id: "adios-zed-ide".to_string(),
            user_id: "demo-user".to_string(),
            reporting_period: (metrics.session_start, Utc::now()),
            metrics: metrics.clone(),
            active_features: state.user_preferences.clone(),
            license_tier: "community".to_string(),
        }
    }

    /// Get plugin information
    pub fn name(&self) -> &str {
        "adios-zed-ide"
    }

    pub fn version(&self) -> &str {
        "1.0.0"
    }

    pub fn description(&self) -> &str {
        "Professional AI-enhanced code editor optimized for data engineering and ML workflows"
    }

    /// Get pricing information
    pub fn pricing_tiers(&self) -> Vec<PricingTier> {
        vec![
            PricingTier {
                name: "Community".to_string(),
                price: 0,
                features: vec![
                    "Basic code editing".to_string(),
                    "Syntax highlighting".to_string(),
                    "File explorer".to_string(),
                    "Git integration".to_string(),
                    "Plugin system".to_string(),
                    "Basic themes".to_string(),
                ],
            },
            PricingTier {
                name: "Pro".to_string(),
                price: 2900, // $29.00 in cents
                features: vec![
                    "All Community features".to_string(),
                    "AI code completion".to_string(),
                    "Advanced debugging".to_string(),
                    "Data preview".to_string(),
                    "Notebook integration".to_string(),
                    "Team synchronization".to_string(),
                    "Performance profiling".to_string(),
                ],
            },
            PricingTier {
                name: "Enterprise".to_string(),
                price: 9900, // $99.00 in cents
                features: vec![
                    "All Pro features".to_string(),
                    "Enterprise authentication".to_string(),
                    "Audit logging".to_string(),
                    "Custom themes".to_string(),
                    "Priority support".to_string(),
                    "Security scanning".to_string(),
                    "Compliance tools".to_string(),
                ],
            },
        ]
    }
}

// Message types for plugin communication
#[derive(Debug, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub file_path: String,
    pub cursor_position: (usize, usize),
    pub context: String,
    pub language: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub success: bool,
    pub completions: Vec<String>,
    pub message: Option<String>,
    pub upgrade_required: bool,
}

impl CompletionResponse {
    pub fn success(completions: Vec<String>) -> Self {
        Self {
            success: true,
            completions,
            message: None,
            upgrade_required: false,
        }
    }

    pub fn upgrade_required(message: &str) -> Self {
        Self {
            success: false,
            completions: vec![],
            message: Some(message.to_string()),
            upgrade_required: true,
        }
    }

    pub fn basic_completion(request: CompletionRequest) -> Self {
        // Basic completion logic without AI
        Self {
            success: true,
            completions: vec![format!("// Basic completion for {}", request.language)],
            message: Some("Upgrade to Pro for AI-powered completions".to_string()),
            upgrade_required: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsageReport {
    pub plugin_id: String,
    pub user_id: String,
    pub reporting_period: (DateTime<Utc>, DateTime<Utc>),
    pub metrics: UsageMetrics,
    pub active_features: UserPreferences,
    pub license_tier: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PricingTier {
    pub name: String,
    pub price: u32, // Price in cents
    pub features: Vec<String>,
}

// Entry point for the plugin
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    info!("Starting AdiOS Zed IDE Plugin v{}", "1.0.0");
    
    // Create and initialize plugin
    let plugin = ZedIdePlugin::new();
    
    info!("Plugin: {}", plugin.name());
    info!("Version: {}", plugin.version());
    info!("Description: {}", plugin.description());
    
    // Display pricing tiers
    info!("Available pricing tiers:");
    for tier in plugin.pricing_tiers() {
        info!("  {} - ${:.2}/month", tier.name, tier.price as f32 / 100.0);
        for feature in &tier.features {
            info!("    • {}", feature);
        }
    }
    
    // Demonstrate feature gating
    info!("\nFeature availability (Community tier):");
    info!("  Basic editing: {}", plugin.is_feature_available("basic_editing").await);
    info!("  AI completion: {}", plugin.is_feature_available("ai_completion").await);
    info!("  Enterprise auth: {}", plugin.is_feature_available("enterprise_auth").await);
    
    // Test AI completion with upgrade prompt
    let completion_request = CompletionRequest {
        file_path: "example.py".to_string(),
        cursor_position: (10, 5),
        context: "def process_data():".to_string(),
        language: "python".to_string(),
    };
    
    let completion_response = plugin.handle_ai_completion(completion_request).await?;
    info!("\nAI Completion Test:");
    info!("  Success: {}", completion_response.success);
    info!("  Upgrade required: {}", completion_response.upgrade_required);
    if let Some(message) = &completion_response.message {
        info!("  Message: {}", message);
    }
    
    // Generate usage report
    let report = plugin.generate_usage_report().await;
    info!("\nUsage Report:");
    info!("  Plugin: {}", report.plugin_id);
    info!("  License tier: {}", report.license_tier);
    info!("  AI completions used: {}", report.metrics.ai_completions_used);
    
    info!("\nAdiOS Zed IDE Plugin demonstration complete!");
    info!("This plugin demonstrates the commercial viability of the AdiOS plugin architecture.");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_plugin_initialization() {
        let plugin = ZedIdePlugin::new();
        
        // Test basic functionality
        assert_eq!(plugin.name(), "adios-zed-ide");
        assert_eq!(plugin.version(), "1.0.0");
        assert!(plugin.is_feature_available("basic_editing").await);
        assert!(plugin.is_feature_available("syntax_highlighting").await);
    }

    #[tokio::test]
    async fn test_feature_gating() {
        let plugin = ZedIdePlugin::new();
        
        // Community features should be available
        assert!(plugin.is_feature_available("basic_editing").await);
        assert!(plugin.is_feature_available("syntax_highlighting").await);
        
        // Pro features should require license (would fail in test without license)
        assert!(!plugin.is_feature_available("ai_completion").await);
        assert!(!plugin.is_feature_available("advanced_debugging").await);
        
        // Enterprise features should require license
        assert!(!plugin.is_feature_available("enterprise_auth").await);
        assert!(!plugin.is_feature_available("audit_logging").await);
    }

    #[tokio::test]
    async fn test_usage_metrics() {
        let plugin = ZedIdePlugin::new();
        
        let report = plugin.generate_usage_report().await;
        assert_eq!(report.plugin_id, "adios-zed-ide");
        assert_eq!(report.metrics.files_opened, 0);
        assert_eq!(report.license_tier, "community");
    }

    #[tokio::test]
    async fn test_ai_completion_feature_gate() {
        let plugin = ZedIdePlugin::new();
        
        let request = CompletionRequest {
            file_path: "test.py".to_string(),
            cursor_position: (10, 5),
            context: "def hello():".to_string(),
            language: "python".to_string(),
        };
        
        let response = plugin.handle_ai_completion(request).await.unwrap();
        assert!(response.upgrade_required);
        assert!(response.message.is_some());
    }

    #[tokio::test]
    async fn test_pricing_tiers() {
        let plugin = ZedIdePlugin::new();
        
        let tiers = plugin.pricing_tiers();
        assert_eq!(tiers.len(), 3);
        
        // Community tier
        assert_eq!(tiers[0].name, "Community");
        assert_eq!(tiers[0].price, 0);
        
        // Pro tier
        assert_eq!(tiers[1].name, "Pro");
        assert_eq!(tiers[1].price, 2900); // $29.00
        
        // Enterprise tier
        assert_eq!(tiers[2].name, "Enterprise");
        assert_eq!(tiers[2].price, 9900); // $99.00
    }
}