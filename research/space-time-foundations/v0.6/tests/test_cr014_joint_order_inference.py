import math
import numpy as np
from benchmarks import cr014_joint_order_inference as cr


def test_feature_extraction_is_permutation_invariant():
    order = np.array([
        [0, 1, 1, 0, 1],
        [0, 0, 1, 0, 1],
        [0, 0, 0, 0, 1],
        [0, 0, 0, 0, 1],
        [0, 0, 0, 0, 0],
    ], dtype=bool)
    f1 = cr.extract_order_features(order)
    perm = np.array([3, 0, 4, 1, 2])
    f2 = cr.extract_order_features(order[np.ix_(perm, perm)])
    assert np.allclose(f1, f2, atol=1e-12)


def test_layered_generator_returns_strict_transitive_order():
    sizes = [3, 4, 3]
    u = cr.random_uniforms_for_layers(sizes, 123)
    order = cr.layered_order_from_uniforms(sizes, u, .5, .1)
    assert not np.any(np.diag(order))
    assert not np.any(order & order.T)
    assert np.all((order.astype(np.int32) @ order.astype(np.int32) > 0) <= order)


def test_interval_order_is_transitive_and_asymmetric():
    order = cr.interval_order_with_length(80, .22, 455)
    assert not np.any(np.diag(order))
    assert not np.any(order & order.T)
    assert np.all((order.astype(np.int32) @ order.astype(np.int32) > 0) <= order)


def test_split_conformal_p_value_has_plus_one_correction():
    train = np.random.default_rng(1).normal(size=(30, len(cr.FEATURE_NAMES)))
    cal = np.random.default_rng(2).normal(size=(20, len(cr.FEATURE_NAMES)))
    model = cr.fit_class_model(2, 128, train, cal)
    pv = model.p_value(np.zeros(len(cr.FEATURE_NAMES)))
    assert 1 / 21 <= pv <= 1.0
    assert pv * 21 == round(pv * 21)


def test_candidate_set_is_set_valued_and_does_not_force_a_dimension():
    train = np.random.default_rng(3).normal(size=(24, len(cr.FEATURE_NAMES)))
    cal = np.random.default_rng(4).normal(size=(24, len(cr.FEATURE_NAMES)))
    models = {d: cr.fit_class_model(d, 128, train + d * .01, cal + d * .01) for d in (2, 3, 4)}
    plausible, pvals = cr.candidate_set(models, np.full(len(cr.FEATURE_NAMES), 1000.0))
    assert isinstance(plausible, list)
    assert set(pvals) == {2, 3, 4}
    assert len(plausible) <= 3


def test_feature_subset_model_scores_full_order_feature_vector():
    indices = np.asarray([0, 6, 7], dtype=np.int64)
    train = np.random.default_rng(55).normal(size=(32, len(cr.FEATURE_NAMES)))
    cal = np.random.default_rng(56).normal(size=(32, len(cr.FEATURE_NAMES)))
    model = cr.fit_class_model(2, 128, train, cal, indices)
    assert math.isfinite(model.p_value(np.zeros(len(cr.FEATURE_NAMES))))
    assert np.array_equal(model.feature_indices, indices)


def test_layered_bitset_relation_count_matches_materialized_order():
    sizes = [8, 8, 8, 8, 8]
    u = cr.random_uniforms_for_layers(sizes, 12345)
    order = cr.layered_order_from_uniforms(sizes, u, .25, .10, .15)
    assert cr.layered_ordering_fraction(sizes, u, .25, .10, .15) == cr.base.ordering_fraction(order)


def test_height_exponent_is_independent_of_myrheim_meyer_fraction():
    order = np.array([
        [0, 1, 1, 1, 1],
        [0, 0, 1, 1, 1],
        [0, 0, 0, 1, 1],
        [0, 0, 0, 0, 1],
        [0, 0, 0, 0, 0],
    ], dtype=bool)
    features = cr.extract_order_features(order)
    height = cr.base.longest_chain(order)
    expected = math.log(height) / math.log(len(order))
    height_index = cr.FEATURE_NAMES.index("height_exponent")
    assert math.isclose(features[height_index], expected, rel_tol=0, abs_tol=1e-12)
    assert "random_unit_interval_order" in cr.NEGATIVE_FAMILIES
