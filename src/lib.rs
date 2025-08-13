use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

pub trait CognitiveData: Serialize {
    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    fn validate(&self) -> Result<(), String> {
        // Basic validation: ensure all fields are present
        // This can be expanded with more sophisticated validation logic
        Ok(())
    }

    fn pretty_print(&self) {
        match self.to_json() {
            Ok(json) => println!("{json}"),
            Err(e) => eprintln!("Failed to serialize to JSON: {e}"),
        }
    }
}

// Output schema for planner mind
#[derive(Debug, Serialize, Deserialize)]
pub struct PlannerOutput {
    pub plan_summary: String,
    pub actions: Vec<Action>,
    #[serde(default)]
    pub insights: Vec<PlannerInsight>,
    #[serde(default)]
    pub evaluation_metrics: Option<EvaluationMetrics>,
}

impl CognitiveData for PlannerOutput {
    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    fn validate(&self) -> Result<(), String> {
        // Basic validation: ensure all fields are present
        // This can be expanded with more sophisticated validation logic
        Ok(())
    }

    fn pretty_print(&self) {
        match self.to_json() {
            Ok(json) => println!("{json}"),
            Err(e) => eprintln!("Failed to serialize to JSON: {e}"),
        }
    }
}

// Define EvaluationMetrics type (replace fields as needed)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationMetrics {
    // Example fields, replace with actual metrics as needed
    pub score: f64,
    pub notes: Option<String>,
}

// Define PlannerInsight type (replace fields as needed)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannerInsight {
    pub insight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionType {
    #[serde(rename = "adjust_parameters")]
    AdjustParameters,
    #[serde(rename = "optimize_batch")]
    OptimizeBatch,
    #[serde(rename = "retry_failed")]
    RetryFailed,
    #[serde(rename = "investigate_performance")]
    InvestigatePerformance,
    #[serde(rename = "increase_resources")]
    IncreaseResources,
    #[serde(rename = "decrease_resources")]
    DecreaseResources,
    #[serde(rename = "upgrade_model")]
    UpgradeModel,
    #[serde(rename = "adjust_prompt")]
    AdjustPrompt,
    #[serde(rename = "system_maintenance")]
    SystemMaintenance,
    #[serde(rename = "code_modification")]
    CodeModification, // Action type for code-related tasks (e.g., AiderMind)
    #[serde(rename = "diagnostic")]
    Diagnostic, // Action type for diagnostic messages or plans
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionPriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)] // Added Clone derive
pub struct Action {
    pub action_type: ActionType,
    pub priority: ActionPriority,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_entity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<HashMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_impact: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReflectionOutput {
    pub summary: String,
    #[serde(default)]
    pub critique: Option<String>,
    #[serde(default)]
    pub improved_response: Option<String>,
    #[serde(default)]
    pub insights: Vec<Insight>,
    #[serde(default)]
    pub recommendations: Vec<String>,
    #[serde(default)]
    pub next_action_suggestion: Option<String>,
    #[serde(default)]
    pub batch_insights: Option<Vec<BatchInsight>>,
    #[serde(default)]
    pub foamlet_insights: Option<Vec<FoamletInsight>>,
}

impl CognitiveData for ReflectionOutput {
    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    fn validate(&self) -> Result<(), String> {
        // Basic validation: ensure all fields are present
        // This can be expanded with more sophisticated validation logic
        Ok(())
    }

    fn pretty_print(&self) {
        match self.to_json() {
            Ok(json) => println!("{json}"),
            Err(e) => eprintln!("Failed to serialize to JSON: {e}"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Insight {
    pub insight_type: String,
    pub detail: String,
    pub confidence: f64,
    #[serde(default)]
    pub metrics: Option<HashMap<String, Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchInsight {
    pub batch_id: String,
    pub tokens_per_second: f64,
    pub duration: f64,
    pub status: String,
    #[serde(default)]
    pub error_count: Option<u32>,
    #[serde(default)]
    pub hallucination_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoamletInsight {
    // Add fields as needed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_planner_output_serialization() {
        let planner_output = PlannerOutput {
            plan_summary: "Optimize LLM inference for batch processing.".to_string(),
            actions: vec![
                Action {
                    action_type: ActionType::OptimizeBatch,
                    priority: ActionPriority::High,
                    description: "Adjust batch size to maximize GPU utilization.".to_string(),
                    target_entity: Some("LLM_Service".to_string()),
                    parameters: Some({
                        let mut map = HashMap::new();
                        map.insert("batch_size".to_string(), json!(32));
                        map
                    }),
                    expected_impact: Some("20% reduction in inference time.".to_string()),
                },
                Action {
                    action_type: ActionType::AdjustPrompt,
                    priority: ActionPriority::Medium,
                    description: "Refine prompt for better token efficiency.".to_string(),
                    target_entity: None,
                    parameters: None,
                    expected_impact: None,
                },
            ],
            insights: vec![PlannerInsight {
                insight: "Current batch size is suboptimal.".to_string(),
            }],
            evaluation_metrics: Some(EvaluationMetrics {
                score: 0.85,
                notes: Some("Initial plan looks good.".to_string()),
            }),
        };

        let serialized = serde_json::to_string_pretty(&planner_output).unwrap();
        println!("Serialized PlannerOutput:\n{serialized}");
        let deserialized: PlannerOutput = serde_json::from_str(&serialized).unwrap();

        assert_eq!(planner_output.plan_summary, deserialized.plan_summary);
        assert_eq!(planner_output.actions.len(), deserialized.actions.len());
        assert_eq!(
            planner_output.actions[0].action_type,
            deserialized.actions[0].action_type
        );
        assert_eq!(
            planner_output.insights[0].insight,
            deserialized.insights[0].insight
        );
        assert_eq!(
            planner_output.evaluation_metrics.unwrap().score,
            deserialized.evaluation_metrics.unwrap().score
        );
    }

    #[test]
    fn test_reflection_output_serialization() {
        let reflection_output = ReflectionOutput {
            summary: "Analysis of recent LLM performance.".to_string(),
            critique: Some("Model showed some hallucination on complex queries.".to_string()),
            improved_response: Some("Consider adding more context to the prompt.".to_string()),
            insights: vec![Insight {
                insight_type: "PerformanceAnomaly".to_string(),
                detail: "Latency increased by 15% during peak hours.".to_string(),
                confidence: 0.95,
                metrics: Some({
                    let mut map = HashMap::new();
                    map.insert("latency_increase_percent".to_string(), json!(15.0));
                    map
                }),
            }],
            recommendations: vec![
                "Implement a caching layer.".to_string(),
                "Retrain model with more diverse data.".to_string(),
            ],
            next_action_suggestion: Some("Investigate caching solutions.".to_string()),
            batch_insights: Some(vec![BatchInsight {
                batch_id: "batch_123".to_string(),
                tokens_per_second: 150.5,
                duration: 10.2,
                status: "completed".to_string(),
                error_count: Some(0),
                hallucination_score: Some(0.1),
            }]),
            foamlet_insights: None,
        };

        let serialized = serde_json::to_string_pretty(&reflection_output).unwrap();
        println!("Serialized ReflectionOutput:\n{serialized}");
        let deserialized: ReflectionOutput = serde_json::from_str(&serialized).unwrap();

        assert_eq!(reflection_output.summary, deserialized.summary);
        assert_eq!(
            reflection_output.insights.len(),
            deserialized.insights.len()
        );
        assert_eq!(
            reflection_output.recommendations[0],
            deserialized.recommendations[0]
        );
        assert_eq!(
            reflection_output.batch_insights.as_ref().unwrap()[0].batch_id,
            deserialized.batch_insights.unwrap()[0].batch_id
        );
    }

    #[test]
    fn test_cognitive_data_to_json() {
        let planner_output = PlannerOutput {
            plan_summary: "Test to_json".to_string(),
            actions: vec![],
            insights: vec![],
            evaluation_metrics: None,
        };
        let json_string = planner_output.to_json().unwrap();
        assert!(json_string.contains("Test to_json"));
    }

    #[test]
    fn test_cognitive_data_pretty_print() {
        let planner_output = PlannerOutput {
            plan_summary: "Test pretty_print".to_string(),
            actions: vec![],
            insights: vec![],
            evaluation_metrics: None,
        };
        // This test primarily checks if it runs without panicking and prints to stdout.
        // Capturing stdout for assertion is more complex and often not necessary for `pretty_print`.
        planner_output.pretty_print();
    }
}
