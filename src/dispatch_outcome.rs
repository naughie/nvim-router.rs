use nvim_rpc_plugin::IntoResponse;
use nvim_rpc_plugin::mp::encode::Untagged;

pub enum DispatchOutcome<Matched, Remaining> {
    MatchedNamespace(Matched),
    RemainingNamespaces(Remaining),
}

impl<Matched: IntoResponse, Remaining: IntoResponse> IntoResponse
    for DispatchOutcome<Matched, Remaining>
{
    type Value = Untagged<Matched::Value, Remaining::Value>;
    type Error = Untagged<Matched::Error, Remaining::Error>;

    fn into_response(self) -> Result<Self::Value, Self::Error> {
        match self {
            Self::MatchedNamespace(outcome) => outcome
                .into_response()
                .map(Untagged::Left)
                .map_err(Untagged::Left),
            Self::RemainingNamespaces(outcome) => outcome
                .into_response()
                .map(Untagged::Right)
                .map_err(Untagged::Right),
        }
    }
}
