pub mod request;
pub mod response;

pub use request::{
    AddFilesRequest, ArtifactFileSpecRequest, CompleteUploadRequest, CreateArtifactRequest,
    CreateExperimentRequest, ListArtifactsQuery, ListExperimentsQuery, LogUrlsQuery,
    MetricAggregatedQuery, MetricBucketsQuery, MetricPointsQuery, MetricSummaryQuery,
};
pub use response::{
    ArtifactCreationResponse, ArtifactDownloadResponse, ArtifactListResponse, ArtifactResponse,
    DeleteExperimentArtifactResponse, ExperimentInputResponse, ExperimentListResponse,
    ExperimentLogResponse, ExperimentResponse, FiniteValuesResponse, LoadLogUrlResponse,
    LoadLogUrlsResponse, MetricBucketResponse, MetricBucketsResponse, MetricDefinitionResponse,
    MetricEntryResponse, MetricGroupResponse, MetricMetadataResponse, MetricOverviewResponse,
    MetricPointResponse, MetricPointsResponse, MetricResponse, MetricSummaryGroupResponse,
    MetricSummaryResponse, MultipartUploadResponse, ObservationResponse,
    PresignedArtifactFileUploadUrlsResponse, PresignedArtifactFileUrlResponse,
    PresignedUploadUrlResponse, SeriesBucketsResponse, SeriesKeyResponse, SeriesOverviewResponse,
    SeriesPointsResponse, SeriesStatisticsResponse,
};

use reqwest::Url;

use crate::{ClientError, WebSocketClient, transport::ApiTransport, websocket::WebSocketError};

pub struct ExperimentClient<'a> {
    transport: &'a ApiTransport,
}

impl<'a> ExperimentClient<'a> {
    pub(crate) fn new(transport: &'a ApiTransport) -> Self {
        Self { transport }
    }

    pub fn create(
        &self,
        request: CreateExperimentRequest,
    ) -> Result<ExperimentResponse, ClientError> {
        self.transport.post_json("experiments", Some(request))
    }

    pub fn get(&self, experiment_num: i32) -> Result<ExperimentResponse, ClientError> {
        self.transport
            .get_json(format!("experiments/{experiment_num}"))
    }

    pub fn list(&self, query: ListExperimentsQuery) -> Result<ExperimentListResponse, ClientError> {
        let mut url = self.transport.join("experiments");
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(page) = query.page {
                pairs.append_pair("page", &page.to_string());
            }
            if let Some(per_page) = query.per_page {
                pairs.append_pair("per_page", &per_page.to_string());
            }
        }

        self.transport.get_json(url)
    }

    pub fn latest(&self) -> Result<Option<ExperimentResponse>, ClientError> {
        self.transport.get_json("experiments/latest")
    }

    pub fn metric_metadata(
        &self,
        experiment_num: i32,
    ) -> Result<MetricMetadataResponse, ClientError> {
        self.transport
            .get_json(format!("experiments/{experiment_num}/metrics/metadata"))
    }

    pub fn metric_summary(
        &self,
        experiment_num: i32,
        query: MetricSummaryQuery,
    ) -> Result<Option<MetricSummaryResponse>, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/metrics/summary"));
        url.query_pairs_mut().append_pair("metric", &query.metric);

        self.transport.get_optional_json(url)
    }

    pub fn metrics(
        &self,
        experiment_num: i32,
        query: MetricAggregatedQuery,
    ) -> Result<Option<MetricResponse>, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/metrics"));
        url.query_pairs_mut()
            .append_pair("metric", &query.metric)
            .append_pair("max_points", &query.max_points.to_string())
            .append_pair(
                "downsampling_factor",
                &query.downsampling_factor.to_string(),
            );

        self.transport.get_optional_json(url)
    }

    /// The definition of each metric and the state of each of its series.
    pub fn metric_overview(
        &self,
        experiment_num: i32,
    ) -> Result<MetricOverviewResponse, ClientError> {
        self.transport
            .get_json(format!("experiments/{experiment_num}/metrics/overview"))
    }

    /// Every series of a metric as the buckets of a chart.
    pub fn metric_buckets(
        &self,
        experiment_num: i32,
        query: MetricBucketsQuery,
    ) -> Result<MetricBucketsResponse, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/metrics/buckets"));
        append_buckets_query(&query, &mut url);

        self.transport.get_json(url)
    }

    /// The first points of every series of a metric, as they were logged.
    pub fn metric_points(
        &self,
        experiment_num: i32,
        query: MetricPointsQuery,
    ) -> Result<MetricPointsResponse, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/metrics/points"));
        append_points_query(&query, &mut url);

        self.transport.get_json(url)
    }

    fn format_websocket_url(&self, experiment_num: i32) -> Url {
        self.transport
            .join_websocket(&format!("experiments/{experiment_num}/ws"))
    }

    pub fn websocket_url(&self, experiment_num: i32) -> String {
        self.format_websocket_url(experiment_num).to_string()
    }

    pub fn create_run_websocket(
        &self,
        experiment_num: i32,
    ) -> Result<WebSocketClient, WebSocketError> {
        let mut ws_client = WebSocketClient::new();
        ws_client.connect(self.format_websocket_url(experiment_num), self.transport)?;

        Ok(ws_client)
    }

    pub fn cancel(&self, experiment_num: i32) -> Result<(), ClientError> {
        self.transport
            .post(format!("experiments/{experiment_num}/cancel"), None::<()>)
    }

    pub fn create_artifact(
        &self,
        experiment_num: i32,
        request: CreateArtifactRequest,
    ) -> Result<ArtifactCreationResponse, ClientError> {
        self.transport.post_json(
            format!("experiments/{experiment_num}/artifacts"),
            Some(request),
        )
    }

    pub fn add_artifact_files(
        &self,
        experiment_num: i32,
        artifact_id: impl std::fmt::Display,
        request: AddFilesRequest,
    ) -> Result<ArtifactCreationResponse, ClientError> {
        self.transport.post_json(
            format!("experiments/{experiment_num}/artifacts/{artifact_id}/files"),
            Some(request),
        )
    }

    pub fn complete_artifact_upload(
        &self,
        experiment_num: i32,
        artifact_id: impl std::fmt::Display,
        request: CompleteUploadRequest,
    ) -> Result<(), ClientError> {
        self.transport.post(
            format!("experiments/{experiment_num}/artifacts/{artifact_id}/complete"),
            Some(request),
        )
    }

    pub fn presign_artifact_download(
        &self,
        experiment_num: i32,
        artifact_id: impl std::fmt::Display,
    ) -> Result<ArtifactDownloadResponse, ClientError> {
        self.transport.get_json(format!(
            "experiments/{experiment_num}/artifacts/{artifact_id}/download"
        ))
    }

    pub fn list_artifacts(
        &self,
        experiment_num: i32,
        query: ListArtifactsQuery,
    ) -> Result<ArtifactListResponse, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/artifacts"));
        if let Some(name) = query.name {
            url.query_pairs_mut().append_pair("name", &name);
        }

        self.transport.get_json(url)
    }

    pub fn delete_artifact(
        &self,
        experiment_num: i32,
        artifact_id: impl std::fmt::Display,
    ) -> Result<DeleteExperimentArtifactResponse, ClientError> {
        self.transport.delete_json(format!(
            "experiments/{experiment_num}/artifacts/{artifact_id}"
        ))
    }

    pub fn realtime_logs(&self, experiment_num: i32) -> Result<ExperimentLogResponse, ClientError> {
        self.transport
            .get_json(format!("experiments/{experiment_num}/logs/realtime"))
    }

    pub fn logs(
        &self,
        experiment_num: i32,
        query: LogUrlsQuery,
    ) -> Result<LoadLogUrlsResponse, ClientError> {
        let mut url = self
            .transport
            .join(&format!("experiments/{experiment_num}/logs"));
        if let Some(start) = query.start {
            url.query_pairs_mut()
                .append_pair("start", &start.to_string());
        }

        self.transport.get_json(url)
    }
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
