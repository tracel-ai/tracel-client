pub mod request;
pub mod response;

mod body;

use std::collections::HashMap;

use reqwest::Url;
use serde_json::Value;

use crate::{
    ClientError, WebSocketClient,
    console::experiment::{
        body::CreateExperimentSchema,
        request::{
            ExperimentLogQueryRequest, ListExperimentsQuery, MetricAggregatedQuery,
            MetricBucketsQuery, MetricPointsQuery, MetricSummaryQuery,
        },
        response::{
            ActivityTreeResponse, ExperimentDetailsResponse, ExperimentLogQueryResponse,
            ExperimentResponse, MetricBucketsResponse, MetricMetadataResponse,
            MetricOverviewResponse, MetricPointsResponse, MetricResponse, MetricSummaryResponse,
        },
    },
    console::{Client, PageResponse, page::append_page},
    websocket::WebSocketError,
};

impl Client {
    /// List project experiments using the v1 API.
    pub fn get_project_experiments(
        &self,
        owner_name: &str,
        project_name: &str,
        query: ListExperimentsQuery,
    ) -> Result<PageResponse<ExperimentDetailsResponse>, ClientError> {
        let mut url = self
            .transport
            .join(&format!("projects/{owner_name}/{project_name}/experiments"));
        append_list_query(&query, &mut url);

        self.transport.get_json(url)
    }

    /// Get an experiment by number using the v1 API.
    pub fn get_experiment(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<ExperimentDetailsResponse, ClientError> {
        self.transport.get_json(format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}"
        ))
    }

    /// Get the latest project experiment, or `None`, using the v1 API.
    pub fn get_project_latest_experiment(
        &self,
        owner_name: &str,
        project_name: &str,
    ) -> Result<Option<ExperimentDetailsResponse>, ClientError> {
        self.transport.get_json(format!(
            "projects/{owner_name}/{project_name}/experiments/latest"
        ))
    }

    /// Get one metric series, or `None` for HTTP 204, using the v1 API.
    pub fn get_metrics(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
        query: MetricAggregatedQuery,
    ) -> Result<Option<MetricResponse>, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics"
        ));
        append_metric_query(&query, &mut url);

        self.transport.get_optional_json(url)
    }

    /// Get experiment metric metadata using the v1 API.
    pub fn get_metric_metadata(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<MetricMetadataResponse, ClientError> {
        self.transport.get_json(format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics/metadata"
        ))
    }

    /// Get a metric summary, or `None` for HTTP 204, using the v1 API.
    pub fn get_metric_summary(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
        query: MetricSummaryQuery,
    ) -> Result<Option<MetricSummaryResponse>, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics/summary"
        ));
        url.query_pairs_mut().append_pair("metric", &query.metric);

        self.transport.get_optional_json(url)
    }

    /// Get the definition of each metric and the state of each of its series.
    pub fn get_metric_overview(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<MetricOverviewResponse, ClientError> {
        self.transport.get_json(format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics/overview"
        ))
    }

    /// Get every series of a metric as the buckets of a chart.
    pub fn get_metric_buckets(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
        query: MetricBucketsQuery,
    ) -> Result<MetricBucketsResponse, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics/buckets"
        ));
        append_buckets_query(&query, &mut url);

        self.transport.get_json(url)
    }

    /// Get the first points of every series of a metric, as they were logged.
    pub fn get_metric_points(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
        query: MetricPointsQuery,
    ) -> Result<MetricPointsResponse, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/metrics/points"
        ));
        append_points_query(&query, &mut url);

        self.transport.get_json(url)
    }

    /// Get the experiment activity tree using the v1 API.
    pub fn get_activities(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<ActivityTreeResponse, ClientError> {
        self.transport.get_json(format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/activities"
        ))
    }

    /// Query experiment logs using the v1 API.
    pub fn query_experiment_logs(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
        request: ExperimentLogQueryRequest,
    ) -> Result<ExperimentLogQueryResponse, ClientError> {
        self.transport.post_json(
            format!("projects/{owner_name}/{project_name}/experiments/{exp_num}/logs/query"),
            Some(request),
        )
    }

    /// Formats a WebSocket URL for the given experiment.
    fn format_websocket_url(&self, owner_name: &str, project_name: &str, exp_num: i32) -> Url {
        self.transport.join_websocket(&format!(
            "projects/{owner_name}/{project_name}/experiments/{exp_num}/ws"
        ))
    }

    /// Create a new experiment for the given project.
    ///
    /// The client must be logged in before calling this method.
    pub fn create_experiment(
        &self,
        owner_name: &str,
        project_name: &str,
        name: Option<String>,
        description: Option<String>,
        attributes: HashMap<String, Value>,
    ) -> Result<ExperimentResponse, ClientError> {
        let path: &str = &format!("projects/{owner_name}/{project_name}/experiments");
        let url = self.transport.join(path);

        // Create a new experiment
        let experiment_response = self.transport.post_json(
            url,
            Some(CreateExperimentSchema {
                name,
                description,
                attributes,
            }),
        )?;

        Ok(experiment_response)
    }

    pub fn create_experiment_run_websocket(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<WebSocketClient, WebSocketError> {
        let mut ws_client = WebSocketClient::new();

        let ws_endpoint = self.format_websocket_url(owner_name, project_name, exp_num);

        ws_client.connect(ws_endpoint, &self.transport)?;

        Ok(ws_client)
    }

    /// Cancel an experiment.
    ///
    /// The client must be logged in before calling this method.
    pub fn cancel_experiment(
        &self,
        owner_name: &str,
        project_name: &str,
        exp_num: i32,
    ) -> Result<(), ClientError> {
        let path = &format!("projects/{owner_name}/{project_name}/experiments/{exp_num}/cancel");
        let url = self.transport.join(path);

        self.transport.post(url, None::<()>)
    }
}

fn append_list_query(query: &ListExperimentsQuery, url: &mut Url) {
    append_page(query.page, url);
    for sort in &query.sort {
        url.query_pairs_mut().append_pair("sort", sort);
    }
}

fn append_metric_query(query: &MetricAggregatedQuery, url: &mut Url) {
    url.query_pairs_mut()
        .append_pair("metric", &query.metric)
        .append_pair("max_points", &query.max_points.to_string())
        .append_pair(
            "downsampling_factor",
            &query.downsampling_factor.to_string(),
        );
}

fn append_step_range(from: Option<u64>, to: Option<u64>, url: &mut Url) {
    if let Some(from) = from {
        url.query_pairs_mut().append_pair("from", &from.to_string());
    }
    if let Some(to) = to {
        url.query_pairs_mut().append_pair("to", &to.to_string());
    }
}

fn append_buckets_query(query: &MetricBucketsQuery, url: &mut Url) {
    url.query_pairs_mut().append_pair("metric", &query.metric);
    append_step_range(query.from, query.to, url);
    if let Some(buckets) = query.buckets {
        url.query_pairs_mut()
            .append_pair("buckets", &buckets.to_string());
    }
}

fn append_points_query(query: &MetricPointsQuery, url: &mut Url) {
    url.query_pairs_mut().append_pair("metric", &query.metric);
    append_step_range(query.from, query.to, url);
    if let Some(limit) = query.limit {
        url.query_pairs_mut()
            .append_pair("limit", &limit.to_string());
    }
}
